use serde_json::Value;
use uuid::Uuid;
use common::{AppError, Result, UserId, ProjectId, TrackId, ClipId, PresetId};
use crate::entities::*;

#[derive(Debug, Clone)]
pub struct ClipBuilder {
    start_bar: i32,
    length_bars: i32,
    pattern_json: Value,
}

impl ClipBuilder {
    pub fn new() -> Self {
        Self {
            start_bar: 0,
            length_bars: 1,
            pattern_json: Value::Object(serde_json::Map::new()),
        }
    }
    
    pub fn start_bar(mut self, start_bar: i32) -> Self {
        self.start_bar = start_bar;
        self
    }
    
    pub fn length_bars(mut self, length_bars: i32) -> Self {
        self.length_bars = length_bars;
        self
    }
    
    pub fn pattern_json(mut self, pattern_json: Value) -> Self {
        self.pattern_json = pattern_json;
        self
    }
    
    pub fn build(self) -> Result<Clip> {
        if self.length_bars <= 0 {
            return Err(AppError::validation("Length must be greater than 0"));
        }
        
        if self.start_bar < 0 {
            return Err(AppError::validation("Start bar must be non-negative"));
        }
        
        // Validate pattern has max 64 steps
        if let Some(steps) = self.pattern_json.get("steps") {
            if let Some(steps_array) = steps.as_array() {
                if steps_array.len() > 64 {
                    return Err(AppError::validation("Pattern cannot have more than 64 steps"));
                }
            }
        }
        
        Ok(Clip {
            id: ClipId(Uuid::new_v4()),
            track_id: TrackId(Uuid::new_v4()), // Will be set when adding to track
            start_bar: self.start_bar,
            length_bars: self.length_bars,
            pattern_json: self.pattern_json,
        })
    }
}

#[derive(Debug, Clone)]
pub struct TrackBuilder {
    track_type: TrackType,
    volume: f32,
    pan: f32,
    order_index: i32,
    clips: Vec<Clip>,
}

impl TrackBuilder {
    pub fn new(track_type: TrackType) -> Self {
        Self {
            track_type,
            volume: 1.0,
            pan: 0.0,
            order_index: 0,
            clips: Vec::new(),
        }
    }
    
    pub fn volume(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }
    
    pub fn pan(mut self, pan: f32) -> Self {
        self.pan = pan;
        self
    }
    
    pub fn order_index(mut self, order_index: i32) -> Self {
        self.order_index = order_index;
        self
    }
    
    pub fn add_clip(mut self, clip: Clip) -> Self {
        self.clips.push(clip);
        self
    }
    
    pub fn build(self) -> Result<Track> {
        if self.volume < 0.0 || self.volume > 2.0 {
            return Err(AppError::validation("Volume must be between 0.0 and 2.0"));
        }
        
        if self.pan < -1.0 || self.pan > 1.0 {
            return Err(AppError::validation("Pan must be between -1.0 and 1.0"));
        }
        
        Ok(Track {
            id: TrackId(Uuid::new_v4()),
            project_id: ProjectId(Uuid::new_v4()), // Will be set when adding to project
            track_type: self.track_type,
            volume: self.volume,
            pan: self.pan,
            mute: false,
            solo: false,
            order_index: self.order_index,
        })
    }
}

#[derive(Debug, Clone)]
pub struct SoundProjectBuilder {
    title: String,
    bpm: u32,
    key: String,
    time_signature: String,
    is_public: bool,
    tracks: Vec<Track>,
}

impl SoundProjectBuilder {
    pub fn new(title: String) -> Self {
        Self {
            title,
            bpm: 120,
            key: "C".to_string(),
            time_signature: "4/4".to_string(),
            is_public: false,
            tracks: Vec::new(),
        }
    }
    
    pub fn bpm(mut self, bpm: u32) -> Self {
        self.bpm = bpm;
        self
    }
    
    pub fn key(mut self, key: String) -> Self {
        self.key = key;
        self
    }
    
    pub fn time_signature(mut self, time_signature: String) -> Self {
        self.time_signature = time_signature;
        self
    }
    
    pub fn is_public(mut self, is_public: bool) -> Self {
        self.is_public = is_public;
        self
    }
    
    pub fn add_track(mut self, track: Track) -> Self {
        self.tracks.push(track);
        self
    }
    
    pub fn build(self) -> Result<Project> {
        if self.bpm < 60 || self.bpm > 200 {
            return Err(AppError::validation("BPM must be between 60 and 200"));
        }
        
        if self.title.trim().is_empty() {
            return Err(AppError::validation("Title cannot be empty"));
        }
        
        Ok(Project {
            id: ProjectId(Uuid::new_v4()),
            owner_id: UserId(Uuid::new_v4()), // Will be set when creating
            title: self.title,
            bpm: self.bpm,
            key: self.key,
            time_signature: self.time_signature,
            is_public: self.is_public,
            parent_project_id: None,
            like_count: 0,
            created_at: time::OffsetDateTime::now_utc(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct PresetBuilder {
    name: String,
    category: String,
    data_json: Value,
    price_cents: u32,
    is_listed: bool,
}

impl PresetBuilder {
    pub fn new(name: String, category: String) -> Self {
        Self {
            name,
            category,
            data_json: Value::Object(serde_json::Map::new()),
            price_cents: 0,
            is_listed: false,
        }
    }
    
    pub fn data_json(mut self, data_json: Value) -> Self {
        self.data_json = data_json;
        self
    }
    
    pub fn price_cents(mut self, price_cents: u32) -> Self {
        self.price_cents = price_cents;
        self
    }
    
    pub fn is_listed(mut self, is_listed: bool) -> Self {
        self.is_listed = is_listed;
        self
    }
    
    pub fn build(self) -> Result<Preset> {
        if self.name.trim().is_empty() {
            return Err(AppError::validation("Preset name cannot be empty"));
        }
        
        if self.category.trim().is_empty() {
            return Err(AppError::validation("Preset category cannot be empty"));
        }
        
        Ok(Preset {
            id: PresetId(Uuid::new_v4()),
            owner_id: UserId(Uuid::new_v4()), // Will be set when creating
            name: self.name,
            category: self.category,
            data_json: self.data_json,
            price_cents: self.price_cents,
            is_listed: self.is_listed,
            created_at: time::OffsetDateTime::now_utc(),
        })
    }
}
