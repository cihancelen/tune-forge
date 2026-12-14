#[cfg(test)]
mod tests {
    use domain::builders::*;
    use domain::entities::*;
    use serde_json::json;

    #[test]
    fn test_clip_builder_success() {
        let pattern = json!({
            "steps": [1, 0, 1, 0, 1, 0, 1, 0],
            "velocity": 0.8
        });
        
        let clip = ClipBuilder::new()
            .start_bar(0)
            .length_bars(4)
            .pattern_json(pattern)
            .build();
        
        assert!(clip.is_ok());
        let clip = clip.unwrap();
        assert_eq!(clip.start_bar, 0);
        assert_eq!(clip.length_bars, 4);
    }

    #[test]
    fn test_clip_builder_invalid_length() {
        let pattern = json!({
            "steps": [1, 0, 1, 0]
        });
        
        let clip = ClipBuilder::new()
            .start_bar(0)
            .length_bars(0) // Invalid: length must be > 0
            .pattern_json(pattern)
            .build();
        
        assert!(clip.is_err());
    }

    #[test]
    fn test_clip_builder_too_many_steps() {
        let steps: Vec<i32> = (0..65).collect(); // 65 steps - too many
        let pattern = json!({
            "steps": steps
        });
        
        let clip = ClipBuilder::new()
            .start_bar(0)
            .length_bars(4)
            .pattern_json(pattern)
            .build();
        
        assert!(clip.is_err());
    }

    #[test]
    fn test_track_builder_success() {
        let track = TrackBuilder::new(TrackType::Drums)
            .volume(0.8)
            .pan(-0.5)
            .order_index(1)
            .build();
        
        assert!(track.is_ok());
        let track = track.unwrap();
        assert_eq!(track.track_type, TrackType::Drums);
        assert_eq!(track.volume, 0.8);
        assert_eq!(track.pan, -0.5);
        assert_eq!(track.order_index, 1);
    }

    #[test]
    fn test_track_builder_invalid_volume() {
        let track = TrackBuilder::new(TrackType::Bass)
            .volume(2.5) // Invalid: volume must be <= 2.0
            .build();
        
        assert!(track.is_err());
    }

    #[test]
    fn test_track_builder_invalid_pan() {
        let track = TrackBuilder::new(TrackType::Lead)
            .pan(1.5) // Invalid: pan must be <= 1.0
            .build();
        
        assert!(track.is_err());
    }

    #[test]
    fn test_sound_project_builder_success() {
        let track = TrackBuilder::new(TrackType::Drums).build().unwrap();
        
        let project = SoundProjectBuilder::new("My Song".to_string())
            .bpm(120)
            .key("C".to_string())
            .time_signature("4/4".to_string())
            .is_public(true)
            .add_track(track)
            .build();
        
        assert!(project.is_ok());
        let project = project.unwrap();
        assert_eq!(project.title, "My Song");
        assert_eq!(project.bpm, 120);
        assert_eq!(project.key, "C");
        assert_eq!(project.time_signature, "4/4");
        assert!(project.is_public);
    }

    #[test]
    fn test_sound_project_builder_no_tracks() {
        let project = SoundProjectBuilder::new("Empty Song".to_string())
            .bpm(120)
            .build();
        
        // Tracks are added after the project is created, so an empty project is valid
        assert!(project.is_ok());
    }

    #[test]
    fn test_sound_project_builder_invalid_bpm() {
        let track = TrackBuilder::new(TrackType::Drums).build().unwrap();
        
        let project = SoundProjectBuilder::new("My Song".to_string())
            .bpm(50) // Invalid: BPM must be >= 60
            .add_track(track)
            .build();
        
        assert!(project.is_err());
    }

    #[test]
    fn test_sound_project_builder_empty_title() {
        let track = TrackBuilder::new(TrackType::Drums).build().unwrap();
        
        let project = SoundProjectBuilder::new("".to_string()) // Empty title
            .add_track(track)
            .build();
        
        assert!(project.is_err());
    }

    #[test]
    fn test_preset_builder_success() {
        let data = json!({
            "type": "drum_pattern",
            "pattern": [1, 0, 1, 0, 1, 0, 1, 0]
        });
        
        let preset = PresetBuilder::new("Kick Pattern".to_string(), "Drums".to_string())
            .data_json(data)
            .price_cents(999)
            .build();
        
        assert!(preset.is_ok());
        let preset = preset.unwrap();
        assert_eq!(preset.name, "Kick Pattern");
        assert_eq!(preset.category, "Drums");
        assert_eq!(preset.price_cents, 999);
    }

    #[test]
    fn test_preset_builder_empty_name() {
        let preset = PresetBuilder::new("".to_string(), "Drums".to_string())
            .build();
        
        assert!(preset.is_err());
    }

    #[test]
    fn test_preset_builder_empty_category() {
        let preset = PresetBuilder::new("Kick Pattern".to_string(), "".to_string())
            .build();
        
        assert!(preset.is_err());
    }
}
