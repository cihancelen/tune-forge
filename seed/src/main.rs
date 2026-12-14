use infra::AuthService;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const TEST_HANDLE: &str = "testuser";
const TEST_PASSWORD: &str = "password123";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost:5432/soundbuilder".to_string());

    let pool = PgPool::connect(&database_url).await?;
    infra::run_migrations(&pool).await?;

    println!("🌱 Starting seed data insertion...");

    // The seed is safe to run more than once.
    let already_seeded: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE handle = $1)")
            .bind(TEST_HANDLE)
            .fetch_one(&pool)
            .await?;
    if already_seeded {
        println!("✅ Test user '{TEST_HANDLE}' already exists; nothing to do.");
        return Ok(());
    }

    let mut tx = pool.begin().await?;

    // Test user (the JWT secret is irrelevant for hashing passwords)
    let user_id = Uuid::new_v4();
    let pw_hash = AuthService::new("seed").hash_password(TEST_PASSWORD)?;
    sqlx::query(
        "INSERT INTO users (id, handle, display_name, bio, pw_hash) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(user_id)
    .bind(TEST_HANDLE)
    .bind("Test User")
    .bind("A test user for development")
    .bind(pw_hash)
    .execute(&mut *tx)
    .await?;
    println!("✅ Created test user: {TEST_HANDLE}");

    // Test project
    let project_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO projects (id, owner_id, title, bpm, key, time_signature, is_public)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(project_id)
    .bind(user_id)
    .bind("My First Beat")
    .bind(120_i32)
    .bind("C")
    .bind("4/4")
    .bind(true)
    .execute(&mut *tx)
    .await?;
    println!("✅ Created test project: My First Beat");

    // One track per type, each with a four-bar clip
    let tracks = [
        (
            "Drums",
            json!({
                "steps": [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
                "velocity": 0.8,
                "sound": "kick"
            }),
        ),
        (
            "Bass",
            json!({
                "steps": [1, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0],
                "velocity": 0.7,
                "notes": ["C2", "C2", "F2", "G2"]
            }),
        ),
        (
            "Chords",
            json!({
                "steps": [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
                "velocity": 0.6,
                "chord": "Cmaj"
            }),
        ),
        (
            "Lead",
            json!({
                "steps": [0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0],
                "velocity": 0.5,
                "notes": ["C4", "E4", "G4", "C5"]
            }),
        ),
    ];

    for (order_index, (track_type, pattern)) in tracks.into_iter().enumerate() {
        let track_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO tracks (id, project_id, track_type, volume, pan, order_index)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(track_id)
        .bind(project_id)
        .bind(track_type)
        .bind(1.0_f32)
        .bind(0.0_f32)
        .bind(order_index as i32)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO clips (id, track_id, start_bar, length_bars, pattern_json)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(Uuid::new_v4())
        .bind(track_id)
        .bind(0_i32)
        .bind(4_i32)
        .bind(pattern)
        .execute(&mut *tx)
        .await?;

        println!("✅ Created {track_type} track with one clip");
    }

    // Marketplace presets: two paid, two free
    let presets = [
        (
            "Drums",
            999_i32,
            json!({
                "type": "drum_pattern",
                "pattern": [1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0],
                "sounds": { "kick": "kick_808", "snare": "snare_analog", "hihat": "hihat_closed" }
            }),
        ),
        (
            "Bass",
            0,
            json!({
                "type": "bass_line",
                "pattern": [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
                "notes": ["C2", "C2", "F2", "G2"],
                "sound": "bass_synth"
            }),
        ),
        (
            "Melody",
            999,
            json!({
                "type": "melody",
                "pattern": [0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0],
                "notes": ["C4", "E4", "G4", "C5"],
                "sound": "lead_synth"
            }),
        ),
        (
            "Effects",
            0,
            json!({
                "type": "effect_chain",
                "effects": [
                    { "type": "reverb", "amount": 0.3 },
                    { "type": "delay", "amount": 0.2 },
                    { "type": "filter", "cutoff": 0.7 }
                ]
            }),
        ),
    ];

    for (i, (category, price_cents, data)) in presets.into_iter().enumerate() {
        let name = format!("{category} Preset {}", i + 1);
        sqlx::query(
            "INSERT INTO presets (id, owner_id, name, category, data_json, price_cents, is_listed)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(&name)
        .bind(category)
        .bind(data)
        .bind(price_cents)
        .bind(true)
        .execute(&mut *tx)
        .await?;

        let kind = if price_cents > 0 { "paid" } else { "free" };
        println!("✅ Created {kind} preset: {name}");
    }

    tx.commit().await?;

    println!("\n🎉 Seed data insertion completed successfully!");
    println!("\nTest credentials:");
    println!("  Handle: {TEST_HANDLE}");
    println!("  Password: {TEST_PASSWORD}");
    println!("\nTest project: My First Beat (120 BPM, key of C, 4 tracks, 4 clips)");

    Ok(())
}
