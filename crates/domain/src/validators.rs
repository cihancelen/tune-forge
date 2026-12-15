use common::{AppError, Result};

pub fn validate_handle(handle: &str) -> Result<()> {
    if handle.len() < 3 || handle.len() > 30 {
        return Err(AppError::validation("Handle must be between 3 and 30 characters"));
    }
    
    if !handle.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
        return Err(AppError::validation("Handle can only contain alphanumeric characters, underscores, and hyphens"));
    }
    
    Ok(())
}

pub fn validate_display_name(display_name: &str) -> Result<()> {
    if display_name.trim().is_empty() {
        return Err(AppError::validation("Display name cannot be empty"));
    }
    
    if display_name.len() > 100 {
        return Err(AppError::validation("Display name cannot exceed 100 characters"));
    }
    
    Ok(())
}

pub fn validate_bio(bio: &str) -> Result<()> {
    if bio.len() > 500 {
        return Err(AppError::validation("Bio cannot exceed 500 characters"));
    }
    
    Ok(())
}

pub fn validate_project_title(title: &str) -> Result<()> {
    if title.trim().is_empty() {
        return Err(AppError::validation("Project title cannot be empty"));
    }
    
    if title.len() > 100 {
        return Err(AppError::validation("Project title cannot exceed 100 characters"));
    }
    
    Ok(())
}

pub fn validate_bpm(bpm: u32) -> Result<()> {
    if bpm < 60 || bpm > 200 {
        return Err(AppError::validation("BPM must be between 60 and 200"));
    }
    
    Ok(())
}

pub fn validate_key(key: &str) -> Result<()> {
    let valid_keys = [
        "C", "C#", "Db", "D", "D#", "Eb", "E", "F", "F#", "Gb", "G", "G#", "Ab", "A", "A#", "Bb", "B"
    ];
    
    if !valid_keys.contains(&key) {
        return Err(AppError::validation("Invalid key signature"));
    }
    
    Ok(())
}

pub fn validate_time_signature(time_signature: &str) -> Result<()> {
    let valid_signatures = ["4/4", "3/4", "2/4", "6/8", "12/8"];
    
    if !valid_signatures.contains(&time_signature) {
        return Err(AppError::validation("Invalid time signature"));
    }
    
    Ok(())
}

pub fn validate_comment_body(body: &str) -> Result<()> {
    if body.trim().is_empty() {
        return Err(AppError::validation("Comment body cannot be empty"));
    }
    
    if body.len() > 1000 {
        return Err(AppError::validation("Comment body cannot exceed 1000 characters"));
    }
    
    Ok(())
}

pub fn validate_preset_name(name: &str) -> Result<()> {
    if name.trim().is_empty() {
        return Err(AppError::validation("Preset name cannot be empty"));
    }
    
    if name.len() > 100 {
        return Err(AppError::validation("Preset name cannot exceed 100 characters"));
    }
    
    Ok(())
}

pub fn validate_preset_category(category: &str) -> Result<()> {
    if category.trim().is_empty() {
        return Err(AppError::validation("Preset category cannot be empty"));
    }
    
    if category.len() > 50 {
        return Err(AppError::validation("Preset category cannot exceed 50 characters"));
    }
    
    Ok(())
}

pub fn validate_password(password: &str) -> Result<()> {
    if password.chars().count() < 8 {
        return Err(AppError::validation("Password must be at least 8 characters"));
    }
    
    if password.len() > 128 {
        return Err(AppError::validation("Password cannot exceed 128 characters"));
    }
    
    Ok(())
}
