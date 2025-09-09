use sqlx::PgPool;
use uuid::Uuid;
use time::OffsetDateTime;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables
    dotenvy::dotenv().ok();
    
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost:5432/soundbuilder".to_string());
    
    // Create database pool
    let pool = PgPool::connect(&database_url).await?;
    
    println!("🌱 Starting seed data insertion...");
    
    // Create test user
    let user_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO users (id, handle, display_name, bio, created_at)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (handle) DO NOTHING
        "#,
        user_id,
        "testuser",
        "Test User",
        "A test user for development",
        OffsetDateTime::now_utc()
    )
    .execute(&pool)
    .await?;
    
    println!("✅ Created test user: testuser");
    
    // Create test project
    let project_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO projects (id, owner_id, title, bpm, key, time_signature, is_public, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
        project_id,
        user_id,
        "My First Beat",
        120,
        "C",
        "4/4",
        true,
        OffsetDateTime::now_utc()
    )
    .execute(&pool)
    .await?;
    
    println!("✅ Created test project: My First Beat");
    
    // Create tracks for the project
    let track_types = ["Drums", "Bass", "Chords", "Lead"];
    let mut track_ids = Vec::new();
    
    for (i, track_type) in track_types.iter().enumerate() {
        let track_id = Uuid::new_v4();
        sqlx::query!(
            r#"
            INSERT INTO tracks (id, project_id, track_type, volume, pan, order_index)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            track_id,
            project_id,
            track_type,
            1.0,
            0.0,
            i as i32
        )
        .execute(&pool)
        .await?;
        
        track_ids.push(track_id);
        println!("✅ Created {} track", track_type);
        
        // Create clips for each track
        let pattern_data = match track_type {
            &"Drums" => json!({
                "steps": [1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0],
                "velocity": 0.8,
                "sound": "kick"
            }),
            &"Bass" => json!({
                "steps": [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
                "velocity": 0.7,
                "note": "C2"
            }),
            &"Chords" => json!({
                "steps": [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
                "velocity": 0.6,
                "chord": "Cmaj"
            }),
            &"Lead" => json!({
                "steps": [0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0],
                "velocity": 0.5,
                "note": "C4"
            }),
            _ => json!({
                "steps": [1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0],
                "velocity": 0.5
            })
        };
        
        let clip_id = Uuid::new_v4();
        sqlx::query!(
            r#"
            INSERT INTO clips (id, track_id, start_bar, length_bars, pattern_json)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            clip_id,
            track_id,
            0,
            4,
            pattern_data
        )
        .execute(&pool)
        .await?;
        
        println!("✅ Created clip for {} track", track_type);
    }
    
    // Create test presets
    let preset_categories = ["Drums", "Bass", "Melody", "Effects"];
    
    for (i, category) in preset_categories.iter().enumerate() {
        let preset_id = Uuid::new_v4();
        let preset_data = match category {
            &"Drums" => json!({
                "type": "drum_pattern",
                "pattern": [1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0],
                "sounds": {
                    "kick": "kick_808",
                    "snare": "snare_analog",
                    "hihat": "hihat_closed"
                }
            }),
            &"Bass" => json!({
                "type": "bass_line",
                "pattern": [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
                "notes": ["C2", "C2", "F2", "G2"],
                "sound": "bass_synth"
            }),
            &"Melody" => json!({
                "type": "melody",
                "pattern": [0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0],
                "notes": ["C4", "E4", "G4", "C5"],
                "sound": "lead_synth"
            }),
            &"Effects" => json!({
                "type": "effect_chain",
                "effects": [
                    {"type": "reverb", "amount": 0.3},
                    {"type": "delay", "amount": 0.2},
                    {"type": "filter", "cutoff": 0.7}
                ]
            }),
            _ => json!({
                "type": "generic",
                "data": "placeholder"
            })
        };
        
        sqlx::query!(
            r#"
            INSERT INTO presets (id, owner_id, name, category, data_json, price_cents, is_listed, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
            preset_id,
            user_id,
            format!("{} Preset {}", category, i + 1),
            category,
            preset_data,
            if i % 2 == 0 { 999 } else { 0 }, // Some free, some paid
            true,
            OffsetDateTime::now_utc()
        )
        .execute(&pool)
        .await?;
        
        println!("✅ Created {} preset: {} Preset {}", 
                if i % 2 == 0 { "paid" } else { "free" }, 
                category, i + 1);
    }
    
    // Create a sample asset
    let asset_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO assets (id, project_id, kind, url, duration_sec, created_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
        asset_id,
        project_id,
        "audio",
        "https://example.com/renders/sample.mp3",
        30,
        OffsetDateTime::now_utc()
    )
    .execute(&pool)
    .await?;
    
    println!("✅ Created sample asset");
    
    println!("\n🎉 Seed data insertion completed successfully!");
    println!("\nTest credentials:");
    println!("  Handle: testuser");
    println!("  Display Name: Test User");
    println!("  Bio: A test user for development");
    println!("\nTest project:");
    println!("  Title: My First Beat");
    println!("  BPM: 120");
    println!("  Key: C");
    println!("  Tracks: 4 (Drums, Bass, Chords, Lead)");
    println!("  Clips: 4 (one per track)");
    println!("\nTest presets:");
    println!("  - Drums Preset 1 (paid: $9.99)");
    println!("  - Bass Preset 2 (free)");
    println!("  - Melody Preset 3 (paid: $9.99)");
    println!("  - Effects Preset 4 (free)");
    
    Ok(())
}
