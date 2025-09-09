use sqlx::PgPool;
use uuid::Uuid;
use common::{AppError, Result, UserId, ProjectId, TrackId, ClipId, PresetId, CommentId, AssetId, PurchaseId};
use domain::entities::*;

pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    pub async fn create(&self, user: &User) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO users (id, handle, display_name, avatar_url, bio, pw_hash, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            user.id.0,
            user.handle,
            user.display_name,
            user.avatar_url,
            user.bio,
            user.pw_hash,
            user.created_at
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(())
    }
    
    pub async fn find_by_handle(&self, handle: &str) -> Result<Option<User>> {
        let row = sqlx::query!(
            r#"
            SELECT id, handle, display_name, avatar_url, bio, pw_hash, created_at
            FROM users
            WHERE handle = $1
            "#,
            handle
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(row.map(|r| User {
            id: UserId(r.id),
            handle: r.handle,
            display_name: r.display_name,
            avatar_url: r.avatar_url,
            bio: r.bio,
            pw_hash: r.pw_hash,
            created_at: r.created_at,
        }))
    }
    
    pub async fn find_by_id(&self, id: UserId) -> Result<Option<User>> {
        let row = sqlx::query!(
            r#"
            SELECT id, handle, display_name, avatar_url, bio, pw_hash, created_at
            FROM users
            WHERE id = $1
            "#,
            id.0
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(row.map(|r| User {
            id: UserId(r.id),
            handle: r.handle,
            display_name: r.display_name,
            avatar_url: r.avatar_url,
            bio: r.bio,
            pw_hash: r.pw_hash,
            created_at: r.created_at,
        }))
    }
}

pub struct ProjectRepository {
    pool: PgPool,
}

impl ProjectRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    pub async fn create(&self, project: &Project) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO projects (id, owner_id, title, bpm, key, time_signature, is_public, parent_project_id, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            project.id.0,
            project.owner_id.0,
            project.title,
            project.bpm as i32,
            project.key,
            project.time_signature,
            project.is_public,
            project.parent_project_id.map(|id| id.0),
            project.created_at
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(())
    }
    
    pub async fn find_by_id(&self, id: ProjectId) -> Result<Option<Project>> {
        let row = sqlx::query!(
            r#"
            SELECT id, owner_id, title, bpm, key, time_signature, is_public, parent_project_id, created_at
            FROM projects
            WHERE id = $1
            "#,
            id.0
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(row.map(|r| Project {
            id: ProjectId(r.id),
            owner_id: UserId(r.owner_id),
            title: r.title,
            bpm: r.bpm as u32,
            key: r.key,
            time_signature: r.time_signature,
            is_public: r.is_public,
            parent_project_id: r.parent_project_id.map(ProjectId),
            created_at: r.created_at,
        }))
    }
    
    pub async fn find_public_projects(&self, limit: i64, offset: i64) -> Result<Vec<Project>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, owner_id, title, bpm, key, time_signature, is_public, parent_project_id, created_at
            FROM projects
            WHERE is_public = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(rows.into_iter().map(|r| Project {
            id: ProjectId(r.id),
            owner_id: UserId(r.owner_id),
            title: r.title,
            bpm: r.bpm as u32,
            key: r.key,
            time_signature: r.time_signature,
            is_public: r.is_public,
            parent_project_id: r.parent_project_id.map(ProjectId),
            created_at: r.created_at,
        }).collect())
    }
}

pub struct TrackRepository {
    pool: PgPool,
}

impl TrackRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    pub async fn create(&self, track: &Track) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO tracks (id, project_id, track_type, volume, pan, mute, solo, order_index)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
            track.id.0,
            track.project_id.0,
            format!("{:?}", track.track_type),
            track.volume,
            track.pan,
            track.mute,
            track.solo,
            track.order_index
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(())
    }
    
    pub async fn find_by_project_id(&self, project_id: ProjectId) -> Result<Vec<Track>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, project_id, track_type, volume, pan, mute, solo, order_index
            FROM tracks
            WHERE project_id = $1
            ORDER BY order_index
            "#,
            project_id.0
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(rows.into_iter().map(|r| Track {
            id: TrackId(r.id),
            project_id: ProjectId(r.project_id),
            track_type: match r.track_type.as_str() {
                "Drums" => TrackType::Drums,
                "Bass" => TrackType::Bass,
                "Chords" => TrackType::Chords,
                "Lead" => TrackType::Lead,
                _ => TrackType::Drums, // Default fallback
            },
            volume: r.volume,
            pan: r.pan,
            mute: r.mute,
            solo: r.solo,
            order_index: r.order_index,
        }).collect())
    }
}

pub struct ClipRepository {
    pool: PgPool,
}

impl ClipRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    pub async fn create(&self, clip: &Clip) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO clips (id, track_id, start_bar, length_bars, pattern_json)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            clip.id.0,
            clip.track_id.0,
            clip.start_bar,
            clip.length_bars,
            clip.pattern_json
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(())
    }
    
    pub async fn find_by_track_id(&self, track_id: TrackId) -> Result<Vec<Clip>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, track_id, start_bar, length_bars, pattern_json
            FROM clips
            WHERE track_id = $1
            ORDER BY start_bar
            "#,
            track_id.0
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(rows.into_iter().map(|r| Clip {
            id: ClipId(r.id),
            track_id: TrackId(r.track_id),
            start_bar: r.start_bar,
            length_bars: r.length_bars,
            pattern_json: r.pattern_json,
        }).collect())
    }
}

pub struct PresetRepository {
    pool: PgPool,
}

impl PresetRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    pub async fn create(&self, preset: &Preset) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO presets (id, owner_id, name, category, data_json, price_cents, is_listed, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
            preset.id.0,
            preset.owner_id.0,
            preset.name,
            preset.category,
            preset.data_json,
            preset.price_cents as i32,
            preset.is_listed,
            preset.created_at
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(())
    }
    
    pub async fn find_listed(&self, limit: i64, offset: i64) -> Result<Vec<Preset>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, owner_id, name, category, data_json, price_cents, is_listed, created_at
            FROM presets
            WHERE is_listed = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))?;
        
        Ok(rows.into_iter().map(|r| Preset {
            id: PresetId(r.id),
            owner_id: UserId(r.owner_id),
            name: r.name,
            category: r.category,
            data_json: r.data_json,
            price_cents: r.price_cents as u32,
            is_listed: r.is_listed,
            created_at: r.created_at,
        }).collect())
    }
}
