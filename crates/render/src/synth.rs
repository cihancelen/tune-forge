//! A small offline synthesizer that turns a project's step patterns into a
//! 16-bit stereo WAV file.
//!
//! Pattern JSON understood by the synth (all fields optional except `steps`):
//!
//! ```json
//! { "steps": [1, 0, 0, 0], "velocity": 0.8,
//!   "sound": "kick" | "snare" | "hihat",        // Drums
//!   "note": "C2", "notes": ["C2", "F2"],        // Bass / Lead (notes cycle per hit)
//!   "chord": "Cmaj" | "Am" | "G7" }             // Chords
//! ```
//!
//! Every step is a sixteenth note and the pattern loops for the clip's length.

use std::f32::consts::{PI, TAU};

use common::{AppError, Result};
use domain::entities::{Clip, Project, Track, TrackType};
use serde_json::Value;

pub const SAMPLE_RATE: u32 = 44_100;
/// Renders are capped so a project cannot produce an arbitrarily large file.
pub const MAX_DURATION_SECS: f32 = 60.0;
const TAIL_SECS: f32 = 0.5;

pub struct RenderedAudio {
    pub wav: Vec<u8>,
    pub duration_secs: f32,
}

/// Sixteenth-note steps in one bar for a time signature such as "4/4" or "6/8".
fn steps_per_bar(time_signature: &str) -> usize {
    let (num, den) = time_signature
        .split_once('/')
        .and_then(|(n, d)| Some((n.trim().parse::<usize>().ok()?, d.trim().parse::<usize>().ok()?)))
        .unwrap_or((4, 4));
    if den == 0 {
        return 16;
    }
    (num * 16 / den).max(1)
}

/// Parses note names like "C4", "F#2" or "Bb3" into a MIDI note number.
fn parse_note(name: &str, default_octave: i32) -> Option<i32> {
    let mut chars = name.trim().chars().peekable();
    let semitone = match chars.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let accidental = match chars.peek() {
        Some('#') => {
            chars.next();
            1
        }
        Some('b') => {
            chars.next();
            -1
        }
        _ => 0,
    };
    let rest: String = chars.collect();
    let octave = if rest.is_empty() { default_octave } else { rest.parse().ok()? };
    Some((octave + 1) * 12 + semitone + accidental)
}

fn midi_to_freq(midi: i32) -> f32 {
    440.0 * 2f32.powf((midi - 69) as f32 / 12.0)
}

/// Parses chord names like "Cmaj", "Am", "F#m7" or "G7" into MIDI notes.
fn parse_chord(name: &str, octave: i32) -> Option<Vec<i32>> {
    let name = name.trim();
    let root_len = match name.chars().nth(1) {
        Some('#') | Some('b') => 2,
        _ => 1,
    };
    if name.len() < root_len {
        return None;
    }
    let (root, quality) = name.split_at(root_len);
    let root = parse_note(root, octave)?;
    let intervals: &[i32] = match quality {
        "" | "maj" | "M" => &[0, 4, 7],
        "m" | "min" => &[0, 3, 7],
        "7" => &[0, 4, 7, 10],
        "maj7" | "M7" => &[0, 4, 7, 11],
        "m7" | "min7" => &[0, 3, 7, 10],
        "dim" => &[0, 3, 6],
        "aug" => &[0, 4, 8],
        "sus2" => &[0, 2, 7],
        "sus4" => &[0, 5, 7],
        _ => &[0, 4, 7],
    };
    Some(intervals.iter().map(|i| root + i).collect())
}

/// Deterministic white noise so renders of the same project are identical.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
}

struct Mixer {
    left: Vec<f32>,
    right: Vec<f32>,
}

impl Mixer {
    /// Adds a mono voice at `start` (in samples) with equal-power panning.
    fn add(&mut self, start: usize, voice: &[f32], gain: f32, pan: f32) {
        let angle = (pan.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
        let (gain_l, gain_r) = (gain * angle.cos(), gain * angle.sin());
        for (i, sample) in voice.iter().enumerate() {
            let Some(index) = start.checked_add(i).filter(|&idx| idx < self.left.len()) else {
                break;
            };
            self.left[index] += sample * gain_l;
            self.right[index] += sample * gain_r;
        }
    }
}

fn samples(secs: f32) -> usize {
    (secs * SAMPLE_RATE as f32) as usize
}

fn kick() -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..samples(0.35))
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let freq = 45.0 + 110.0 * (-t * 28.0).exp();
            phase += TAU * freq / SAMPLE_RATE as f32;
            phase.sin() * (-t * 9.0).exp()
        })
        .collect()
}

fn snare(noise: &mut Noise) -> Vec<f32> {
    (0..samples(0.22))
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let tone = (TAU * 190.0 * t).sin() * (-t * 22.0).exp() * 0.5;
            tone + noise.next() * (-t * 18.0).exp() * 0.6
        })
        .collect()
}

fn hihat(noise: &mut Noise) -> Vec<f32> {
    // First-order high-pass over white noise.
    let mut previous = 0.0f32;
    (0..samples(0.06))
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let white = noise.next();
            let high = white - previous;
            previous = white;
            high * (-t * 70.0).exp() * 0.4
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Saw,
    Square,
    Triangle,
}

/// A single pitched note with a short attack and exponential decay.
fn tone(freq: f32, secs: f32, wave: Wave, decay: f32) -> Vec<f32> {
    let total = samples(secs);
    let attack = samples(0.005).max(1);
    let release = samples(0.02).max(1);
    (0..total)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let phase = (freq * t).fract();
            let raw = match wave {
                Wave::Sine => (TAU * phase).sin(),
                Wave::Saw => 2.0 * phase - 1.0,
                Wave::Square => {
                    if phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
            };
            let fade_in = (i as f32 / attack as f32).min(1.0);
            let fade_out = ((total - i) as f32 / release as f32).min(1.0);
            raw * (-t * decay).exp() * fade_in * fade_out
        })
        .collect()
}

fn mix_into(target: &mut Vec<f32>, voice: &[f32], gain: f32) {
    if target.len() < voice.len() {
        target.resize(voice.len(), 0.0);
    }
    for (t, v) in target.iter_mut().zip(voice) {
        *t += v * gain;
    }
}

/// Builds the sound for the `hit`-th triggered step of a clip.
fn voice_for(
    track_type: &TrackType,
    pattern: &Value,
    hit: usize,
    step_secs: f32,
    key: &str,
    noise: &mut Noise,
) -> Vec<f32> {
    // `notes` cycles per hit, falling back to `note`, then to the project key.
    let note_name = pattern
        .get("notes")
        .and_then(Value::as_array)
        .filter(|notes| !notes.is_empty())
        .and_then(|notes| notes[hit % notes.len()].as_str())
        .or_else(|| pattern.get("note").and_then(Value::as_str));

    match track_type {
        TrackType::Drums => match pattern.get("sound").and_then(Value::as_str).unwrap_or("kick") {
            s if s.contains("snare") || s.contains("clap") => snare(noise),
            s if s.contains("hat") => hihat(noise),
            _ => kick(),
        },
        TrackType::Bass => {
            let midi = note_name
                .and_then(|n| parse_note(n, 2))
                .or_else(|| parse_note(key, 2))
                .unwrap_or(36);
            let freq = midi_to_freq(midi);
            let secs = step_secs * 2.0;
            let mut voice = tone(freq, secs, Wave::Saw, 4.0);
            let sub = tone(freq, secs, Wave::Sine, 3.0);
            for (v, s) in voice.iter_mut().zip(&sub) {
                *v = *v * 0.35 + s * 0.65;
            }
            voice
        }
        TrackType::Chords => {
            let chord = pattern
                .get("chord")
                .and_then(Value::as_str)
                .and_then(|c| parse_chord(c, 3))
                .or_else(|| note_name.and_then(|n| parse_chord(n, 3)))
                .or_else(|| parse_chord(key, 3))
                .unwrap_or_else(|| vec![48, 52, 55]);
            let mut voice = Vec::new();
            let gain = 1.0 / chord.len() as f32;
            for midi in chord {
                mix_into(&mut voice, &tone(midi_to_freq(midi), step_secs * 4.0, Wave::Triangle, 1.5), gain);
            }
            voice
        }
        TrackType::Lead => {
            let midi = note_name
                .and_then(|n| parse_note(n, 4))
                .or_else(|| parse_note(key, 4))
                .unwrap_or(60);
            let mut voice = tone(midi_to_freq(midi), step_secs * 1.5, Wave::Square, 5.0);
            for v in voice.iter_mut() {
                *v *= 0.5;
            }
            voice
        }
    }
}

fn step_is_on(step: &Value) -> bool {
    match step {
        Value::Bool(on) => *on,
        Value::Number(n) => n.as_f64().map(|v| v > 0.0).unwrap_or(false),
        _ => false,
    }
}

fn encode_wav(left: &[f32], right: &[f32]) -> Vec<u8> {
    let data_len = (left.len() * 4) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&2u16.to_le_bytes()); // channels
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 4).to_le_bytes()); // byte rate
    wav.extend_from_slice(&4u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for (l, r) in left.iter().zip(right) {
        wav.extend_from_slice(&((l.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes());
        wav.extend_from_slice(&((r.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes());
    }
    wav
}

/// Renders a project to WAV. Fails when there is nothing audible to render.
pub fn render_project(project: &Project, tracks: &[(Track, Vec<Clip>)]) -> Result<RenderedAudio> {
    let bpm = project.bpm.clamp(20, 400) as f32;
    let step_secs = 60.0 / bpm / 4.0;
    let bar_steps = steps_per_bar(&project.time_signature);
    let bar_secs = step_secs * bar_steps as f32;

    let any_solo = tracks.iter().any(|(track, _)| track.solo);
    let audible: Vec<&(Track, Vec<Clip>)> = tracks
        .iter()
        .filter(|(track, _)| !track.mute && (!any_solo || track.solo))
        .collect();

    let end_bar = audible
        .iter()
        .flat_map(|(_, clips)| clips.iter())
        .map(|clip| (clip.start_bar.max(0) as i64 + clip.length_bars.max(0) as i64) as f32)
        .fold(0.0f32, f32::max);
    if end_bar <= 0.0 {
        return Err(AppError::validation("Project has no audible clips to render"));
    }

    let duration_secs = (end_bar * bar_secs + TAIL_SECS).min(MAX_DURATION_SECS);
    let total = samples(duration_secs);
    let mut mixer = Mixer { left: vec![0.0; total], right: vec![0.0; total] };
    let mut noise = Noise(0x1234_5678);

    for (track, clips) in audible {
        for clip in clips {
            let Some(steps) = clip.pattern_json.get("steps").and_then(Value::as_array) else {
                continue;
            };
            if steps.is_empty() {
                continue;
            }
            let velocity = clip
                .pattern_json
                .get("velocity")
                .and_then(Value::as_f64)
                .map(|v| v.clamp(0.0, 1.0) as f32)
                .unwrap_or(0.8);
            let clip_start_step = clip.start_bar.max(0) as usize * bar_steps;
            let clip_steps = clip.length_bars.max(0) as usize * bar_steps;

            let mut hit = 0;
            for i in 0..clip_steps {
                let start = samples((clip_start_step + i) as f32 * step_secs);
                if start >= total {
                    break;
                }
                if !step_is_on(&steps[i % steps.len()]) {
                    continue;
                }
                let voice = voice_for(
                    &track.track_type,
                    &clip.pattern_json,
                    hit,
                    step_secs,
                    &project.key,
                    &mut noise,
                );
                mixer.add(start, &voice, velocity * track.volume * 0.5, track.pan);
                hit += 1;
            }
        }
    }

    // Normalize only when the mix would clip.
    let peak = mixer
        .left
        .iter()
        .chain(&mixer.right)
        .fold(0.0f32, |peak, s| peak.max(s.abs()));
    if peak > 0.98 {
        let scale = 0.98 / peak;
        mixer.left.iter_mut().chain(mixer.right.iter_mut()).for_each(|s| *s *= scale);
    }

    Ok(RenderedAudio { wav: encode_wav(&mixer.left, &mixer.right), duration_secs })
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{ClipId, ProjectId, TrackId, UserId};
    use serde_json::json;
    use time::OffsetDateTime;

    fn project(bpm: u32) -> Project {
        Project {
            id: ProjectId::new(),
            owner_id: UserId::new(),
            title: "Test".into(),
            bpm,
            key: "C".into(),
            time_signature: "4/4".into(),
            is_public: true,
            parent_project_id: None,
            like_count: 0,
            created_at: OffsetDateTime::now_utc(),
        }
    }

    fn track(track_type: TrackType, pattern: Value, length_bars: i32) -> (Track, Vec<Clip>) {
        let track_id = TrackId::new();
        (
            Track {
                id: track_id,
                project_id: ProjectId::new(),
                track_type,
                volume: 1.0,
                pan: 0.0,
                mute: false,
                solo: false,
                order_index: 0,
            },
            vec![Clip {
                id: ClipId::new(),
                track_id,
                start_bar: 0,
                length_bars,
                pattern_json: pattern,
            }],
        )
    }

    fn peak(wav: &[u8]) -> i16 {
        wav[44..]
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]).saturating_abs())
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn parses_notes_and_chords() {
        assert_eq!(parse_note("A4", 4), Some(69));
        assert_eq!(parse_note("C#2", 4), Some(37));
        assert_eq!(parse_note("Bb", 3), Some(58));
        assert_eq!(parse_note("H2", 4), None);
        assert_eq!(parse_chord("Cmaj", 3), Some(vec![48, 52, 55]));
        assert_eq!(parse_chord("Am", 3), Some(vec![57, 60, 64]));
        assert_eq!(steps_per_bar("6/8"), 12);
    }

    #[test]
    fn renders_audible_wav_of_expected_length() {
        let tracks = vec![
            track(TrackType::Drums, json!({"steps": [1, 0, 0, 0], "sound": "kick"}), 2),
            track(TrackType::Bass, json!({"steps": [1, 0, 0, 0, 0, 0, 0, 0], "note": "C2"}), 2),
            track(TrackType::Chords, json!({"steps": [1], "chord": "Am"}), 1),
            track(TrackType::Lead, json!({"steps": [0, 1], "notes": ["C4", "E4"]}), 2),
        ];
        let audio = render_project(&project(120), &tracks).unwrap();

        // 2 bars at 120 bpm = 4 s, plus the tail.
        assert!((audio.duration_secs - 4.5).abs() < 0.01);
        assert_eq!(&audio.wav[..4], b"RIFF");
        assert_eq!(&audio.wav[8..12], b"WAVE");
        assert_eq!(audio.wav.len(), 44 + samples(audio.duration_secs) * 4);
        assert!(peak(&audio.wav) > 1000, "render should not be silent");
    }

    #[test]
    fn muted_and_empty_projects_are_rejected() {
        assert!(render_project(&project(120), &[]).is_err());

        let mut muted = track(TrackType::Drums, json!({"steps": [1]}), 1);
        muted.0.mute = true;
        assert!(render_project(&project(120), &[muted]).is_err());
    }

    #[test]
    fn duration_is_capped() {
        let long = track(TrackType::Drums, json!({"steps": [1, 0, 0, 0]}), 400);
        let audio = render_project(&project(60), &[long]).unwrap();
        assert!(audio.duration_secs <= MAX_DURATION_SECS);
    }
}
