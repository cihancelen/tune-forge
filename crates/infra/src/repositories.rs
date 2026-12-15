use common::{
    AppError, AssetId, ClipId, CommentId, PresetId, ProjectId, PurchaseId, RenderJobId,
    RenderStatus, Result, TrackId, UserId,
};
use domain::entities::*;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::database::db_error;

// ---------------------------------------------------------------------------
// Users
// ---------------------------------------------------------------------------

pub struct UserRepository {
    pool: PgPool,
}

fn user_from_row(r: &PgRow) -> sqlx::Result<User> {
    Ok(User {
        id: UserId(r.try_get("id")?),
        handle: r.try_get("handle")?,
        display_name: r.try_get("display_name")?,
        avatar_url: r.try_get("avatar_url")?,
        bio: r.try_get("bio")?,
        pw_hash: r.try_get("pw_hash")?,
        created_at: r.try_get("created_at")?,
    })
}

const USER_COLUMNS: &str = "id, handle, display_name, avatar_url, bio, pw_hash, created_at";

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, user: &User) -> Result<()> {
        sqlx::query(
            "INSERT INTO users (id, handle, display_name, avatar_url, bio, pw_hash, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(user.id.0)
        .bind(&user.handle)
        .bind(&user.display_name)
        .bind(&user.avatar_url)
        .bind(&user.bio)
        .bind(&user.pw_hash)
        .bind(user.created_at)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn find_by_handle(&self, handle: &str) -> Result<Option<User>> {
        let row = sqlx::query(&format!("SELECT {USER_COLUMNS} FROM users WHERE handle = $1"))
            .bind(handle)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;

        row.as_ref().map(user_from_row).transpose().map_err(db_error)
    }

    pub async fn find_by_id(&self, id: UserId) -> Result<Option<User>> {
        let row = sqlx::query(&format!("SELECT {USER_COLUMNS} FROM users WHERE id = $1"))
            .bind(id.0)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;

        row.as_ref().map(user_from_row).transpose().map_err(db_error)
    }
}

// ---------------------------------------------------------------------------
// Projects
// ---------------------------------------------------------------------------

pub struct ProjectRepository {
    pool: PgPool,
}

const PROJECT_COLUMNS: &str = "p.id, p.owner_id, p.title, p.bpm, p.key, p.time_signature, \
     p.is_public, p.parent_project_id, p.created_at, \
     (SELECT COUNT(*) FROM likes l WHERE l.project_id = p.id) AS like_count";

fn project_from_row(r: &PgRow) -> sqlx::Result<Project> {
    Ok(Project {
        id: ProjectId(r.try_get("id")?),
        owner_id: UserId(r.try_get("owner_id")?),
        title: r.try_get("title")?,
        bpm: r.try_get::<i32, _>("bpm")? as u32,
        key: r.try_get("key")?,
        time_signature: r.try_get("time_signature")?,
        is_public: r.try_get("is_public")?,
        parent_project_id: r.try_get::<Option<Uuid>, _>("parent_project_id")?.map(ProjectId),
        like_count: r.try_get("like_count")?,
        created_at: r.try_get("created_at")?,
    })
}

impl ProjectRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, project: &Project) -> Result<()> {
        sqlx::query(
            "INSERT INTO projects (id, owner_id, title, bpm, key, time_signature, is_public, parent_project_id, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(project.id.0)
        .bind(project.owner_id.0)
        .bind(&project.title)
        .bind(project.bpm as i32)
        .bind(&project.key)
        .bind(&project.time_signature)
        .bind(project.is_public)
        .bind(project.parent_project_id.map(|id| id.0))
        .bind(project.created_at)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: ProjectId) -> Result<Option<Project>> {
        let row = sqlx::query(&format!(
            "SELECT {PROJECT_COLUMNS} FROM projects p WHERE p.id = $1"
        ))
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        row.as_ref().map(project_from_row).transpose().map_err(db_error)
    }

    pub async fn find_public_projects(&self, limit: i64, offset: i64) -> Result<Vec<Project>> {
        let rows = sqlx::query(&format!(
            "SELECT {PROJECT_COLUMNS} FROM projects p
             WHERE p.is_public = true
             ORDER BY p.created_at DESC, p.id
             LIMIT $1 OFFSET $2"
        ))
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        rows.iter().map(project_from_row).collect::<sqlx::Result<_>>().map_err(db_error)
    }

    pub async fn count_public_projects(&self) -> Result<u64> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects WHERE is_public = true")
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;

        Ok(count as u64)
    }

    /// Copies a project with all of its tracks and clips into a new project
    /// owned by `new_owner`, linked to the source through `parent_project_id`.
    pub async fn fork(&self, source: &Project, new_owner: UserId) -> Result<ProjectId> {
        let new_id = ProjectId::new();
        let mut tx = self.pool.begin().await.map_err(db_error)?;

        sqlx::query(
            "INSERT INTO projects (id, owner_id, title, bpm, key, time_signature, is_public, parent_project_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(new_id.0)
        .bind(new_owner.0)
        .bind(&source.title)
        .bind(source.bpm as i32)
        .bind(&source.key)
        .bind(&source.time_signature)
        .bind(source.is_public)
        .bind(source.id.0)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;

        let track_ids: Vec<Uuid> =
            sqlx::query_scalar("SELECT id FROM tracks WHERE project_id = $1 ORDER BY order_index")
                .bind(source.id.0)
                .fetch_all(&mut *tx)
                .await
                .map_err(db_error)?;

        for old_track_id in track_ids {
            let new_track_id = Uuid::new_v4();

            sqlx::query(
                "INSERT INTO tracks (id, project_id, track_type, volume, pan, mute, solo, order_index)
                 SELECT $1, $2, track_type, volume, pan, mute, solo, order_index
                 FROM tracks WHERE id = $3",
            )
            .bind(new_track_id)
            .bind(new_id.0)
            .bind(old_track_id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;

            sqlx::query(
                "INSERT INTO clips (id, track_id, start_bar, length_bars, pattern_json)
                 SELECT gen_random_uuid(), $1, start_bar, length_bars, pattern_json
                 FROM clips WHERE track_id = $2",
            )
            .bind(new_track_id)
            .bind(old_track_id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        }

        tx.commit().await.map_err(db_error)?;

        Ok(new_id)
    }
}

// ---------------------------------------------------------------------------
// Tracks
// ---------------------------------------------------------------------------

pub struct TrackRepository {
    pool: PgPool,
}

const TRACK_COLUMNS: &str = "id, project_id, track_type, volume, pan, mute, solo, order_index";

fn track_from_row(r: &PgRow) -> sqlx::Result<Track> {
    let track_type: String = r.try_get("track_type")?;
    Ok(Track {
        id: TrackId(r.try_get("id")?),
        project_id: ProjectId(r.try_get("project_id")?),
        track_type: TrackType::parse(&track_type).ok_or_else(|| {
            sqlx::Error::Decode(format!("unknown track type '{track_type}'").into())
        })?,
        volume: r.try_get("volume")?,
        pan: r.try_get("pan")?,
        mute: r.try_get("mute")?,
        solo: r.try_get("solo")?,
        order_index: r.try_get("order_index")?,
    })
}

impl TrackRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, track: &Track) -> Result<()> {
        sqlx::query(
            "INSERT INTO tracks (id, project_id, track_type, volume, pan, mute, solo, order_index)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(track.id.0)
        .bind(track.project_id.0)
        .bind(track.track_type.as_str())
        .bind(track.volume)
        .bind(track.pan)
        .bind(track.mute)
        .bind(track.solo)
        .bind(track.order_index)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: TrackId) -> Result<Option<Track>> {
        let row = sqlx::query(&format!("SELECT {TRACK_COLUMNS} FROM tracks WHERE id = $1"))
            .bind(id.0)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;

        row.as_ref().map(track_from_row).transpose().map_err(db_error)
    }

    pub async fn find_by_project_id(&self, project_id: ProjectId) -> Result<Vec<Track>> {
        let rows = sqlx::query(&format!(
            "SELECT {TRACK_COLUMNS} FROM tracks WHERE project_id = $1 ORDER BY order_index, id"
        ))
        .bind(project_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        rows.iter().map(track_from_row).collect::<sqlx::Result<_>>().map_err(db_error)
    }
}

// ---------------------------------------------------------------------------
// Clips
// ---------------------------------------------------------------------------

pub struct ClipRepository {
    pool: PgPool,
}

fn clip_from_row(r: &PgRow) -> sqlx::Result<Clip> {
    Ok(Clip {
        id: ClipId(r.try_get("id")?),
        track_id: TrackId(r.try_get("track_id")?),
        start_bar: r.try_get("start_bar")?,
        length_bars: r.try_get("length_bars")?,
        pattern_json: r.try_get("pattern_json")?,
    })
}

impl ClipRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, clip: &Clip) -> Result<()> {
        sqlx::query(
            "INSERT INTO clips (id, track_id, start_bar, length_bars, pattern_json)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(clip.id.0)
        .bind(clip.track_id.0)
        .bind(clip.start_bar)
        .bind(clip.length_bars)
        .bind(&clip.pattern_json)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn find_by_track_id(&self, track_id: TrackId) -> Result<Vec<Clip>> {
        let rows = sqlx::query(
            "SELECT id, track_id, start_bar, length_bars, pattern_json
             FROM clips WHERE track_id = $1 ORDER BY start_bar, id",
        )
        .bind(track_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        rows.iter().map(clip_from_row).collect::<sqlx::Result<_>>().map_err(db_error)
    }
}

// ---------------------------------------------------------------------------
// Presets
// ---------------------------------------------------------------------------

pub struct PresetRepository {
    pool: PgPool,
}

const PRESET_COLUMNS: &str =
    "id, owner_id, name, category, data_json, price_cents, is_listed, created_at";

fn preset_from_row(r: &PgRow) -> sqlx::Result<Preset> {
    Ok(Preset {
        id: PresetId(r.try_get("id")?),
        owner_id: UserId(r.try_get("owner_id")?),
        name: r.try_get("name")?,
        category: r.try_get("category")?,
        data_json: r.try_get("data_json")?,
        price_cents: r.try_get::<i32, _>("price_cents")? as u32,
        is_listed: r.try_get("is_listed")?,
        created_at: r.try_get("created_at")?,
    })
}

impl PresetRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, preset: &Preset) -> Result<()> {
        sqlx::query(
            "INSERT INTO presets (id, owner_id, name, category, data_json, price_cents, is_listed, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(preset.id.0)
        .bind(preset.owner_id.0)
        .bind(&preset.name)
        .bind(&preset.category)
        .bind(&preset.data_json)
        .bind(preset.price_cents as i32)
        .bind(preset.is_listed)
        .bind(preset.created_at)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: PresetId) -> Result<Option<Preset>> {
        let row = sqlx::query(&format!("SELECT {PRESET_COLUMNS} FROM presets WHERE id = $1"))
            .bind(id.0)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;

        row.as_ref().map(preset_from_row).transpose().map_err(db_error)
    }

    pub async fn find_listed(&self, limit: i64, offset: i64) -> Result<Vec<Preset>> {
        let rows = sqlx::query(&format!(
            "SELECT {PRESET_COLUMNS} FROM presets
             WHERE is_listed = true
             ORDER BY created_at DESC, id
             LIMIT $1 OFFSET $2"
        ))
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        rows.iter().map(preset_from_row).collect::<sqlx::Result<_>>().map_err(db_error)
    }

    pub async fn count_listed(&self) -> Result<u64> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM presets WHERE is_listed = true")
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;

        Ok(count as u64)
    }
}

// ---------------------------------------------------------------------------
// Likes
// ---------------------------------------------------------------------------

pub struct LikeRepository {
    pool: PgPool,
}

impl LikeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Liking twice is a no-op.
    pub async fn like(&self, user_id: UserId, project_id: ProjectId) -> Result<()> {
        sqlx::query(
            "INSERT INTO likes (user_id, project_id) VALUES ($1, $2)
             ON CONFLICT (user_id, project_id) DO NOTHING",
        )
        .bind(user_id.0)
        .bind(project_id.0)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn unlike(&self, user_id: UserId, project_id: ProjectId) -> Result<()> {
        sqlx::query("DELETE FROM likes WHERE user_id = $1 AND project_id = $2")
            .bind(user_id.0)
            .bind(project_id.0)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;

        Ok(())
    }

    pub async fn count_for_project(&self, project_id: ProjectId) -> Result<i64> {
        sqlx::query_scalar("SELECT COUNT(*) FROM likes WHERE project_id = $1")
            .bind(project_id.0)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)
    }
}

// ---------------------------------------------------------------------------
// Comments
// ---------------------------------------------------------------------------

pub struct CommentRepository {
    pool: PgPool,
}

fn comment_from_row(r: &PgRow) -> sqlx::Result<Comment> {
    Ok(Comment {
        id: CommentId(r.try_get("id")?),
        project_id: ProjectId(r.try_get("project_id")?),
        user_id: UserId(r.try_get("user_id")?),
        body: r.try_get("body")?,
        created_at: r.try_get("created_at")?,
    })
}

impl CommentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, comment: &Comment) -> Result<()> {
        sqlx::query(
            "INSERT INTO comments (id, project_id, user_id, body, created_at)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(comment.id.0)
        .bind(comment.project_id.0)
        .bind(comment.user_id.0)
        .bind(&comment.body)
        .bind(comment.created_at)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn find_by_project_id(
        &self,
        project_id: ProjectId,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Comment>> {
        let rows = sqlx::query(
            "SELECT id, project_id, user_id, body, created_at
             FROM comments WHERE project_id = $1
             ORDER BY created_at, id
             LIMIT $2 OFFSET $3",
        )
        .bind(project_id.0)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        rows.iter().map(comment_from_row).collect::<sqlx::Result<_>>().map_err(db_error)
    }

    pub async fn count_for_project(&self, project_id: ProjectId) -> Result<u64> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM comments WHERE project_id = $1")
            .bind(project_id.0)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;

        Ok(count as u64)
    }
}

// ---------------------------------------------------------------------------
// Purchases
// ---------------------------------------------------------------------------

pub struct PurchaseRepository {
    pool: PgPool,
}

impl PurchaseRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Records a purchase. Returns `false` when it was already recorded (the
    /// same payment intent delivered twice, or the buyer already owns the preset).
    pub async fn record(
        &self,
        buyer_id: UserId,
        preset_id: PresetId,
        amount_cents: u32,
        stripe_payment_intent: &str,
    ) -> Result<bool> {
        let result = sqlx::query(
            "INSERT INTO purchases (id, buyer_id, preset_id, amount_cents, stripe_payment_intent)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT DO NOTHING",
        )
        .bind(PurchaseId::new().0)
        .bind(buyer_id.0)
        .bind(preset_id.0)
        .bind(amount_cents as i32)
        .bind(stripe_payment_intent)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn exists(&self, buyer_id: UserId, preset_id: PresetId) -> Result<bool> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM purchases WHERE buyer_id = $1 AND preset_id = $2)",
        )
        .bind(buyer_id.0)
        .bind(preset_id.0)
        .fetch_one(&self.pool)
        .await
        .map_err(db_error)
    }
}

// ---------------------------------------------------------------------------
// Assets
// ---------------------------------------------------------------------------

pub struct AssetRepository {
    pool: PgPool,
}

impl AssetRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        project_id: ProjectId,
        kind: &str,
        url: &str,
        duration_sec: Option<i32>,
    ) -> Result<AssetId> {
        let id = AssetId::new();
        sqlx::query(
            "INSERT INTO assets (id, project_id, kind, url, duration_sec)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(id.0)
        .bind(project_id.0)
        .bind(kind)
        .bind(url)
        .bind(duration_sec)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(id)
    }
}

// ---------------------------------------------------------------------------
// Render jobs
// ---------------------------------------------------------------------------

pub struct RenderJobRepository {
    pool: PgPool,
}

fn render_job_from_row(r: &PgRow) -> sqlx::Result<RenderJob> {
    let status: String = r.try_get("status")?;
    Ok(RenderJob {
        id: RenderJobId(r.try_get("id")?),
        project_id: ProjectId(r.try_get("project_id")?),
        status: RenderStatus::parse(&status).ok_or_else(|| {
            sqlx::Error::Decode(format!("unknown render status '{status}'").into())
        })?,
        asset_url: r.try_get("asset_url")?,
        error_message: r.try_get("error_message")?,
        created_at: r.try_get("created_at")?,
        completed_at: r.try_get("completed_at")?,
    })
}

impl RenderJobRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, job: &RenderJob) -> Result<()> {
        sqlx::query(
            "INSERT INTO render_jobs (id, project_id, status, asset_url, error_message, created_at, completed_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(job.id.0)
        .bind(job.project_id.0)
        .bind(job.status.as_str())
        .bind(&job.asset_url)
        .bind(&job.error_message)
        .bind(job.created_at)
        .bind(job.completed_at)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn update(&self, job: &RenderJob) -> Result<()> {
        sqlx::query(
            "UPDATE render_jobs
             SET status = $2, asset_url = $3, error_message = $4, completed_at = $5
             WHERE id = $1",
        )
        .bind(job.id.0)
        .bind(job.status.as_str())
        .bind(&job.asset_url)
        .bind(&job.error_message)
        .bind(job.completed_at)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: RenderJobId) -> Result<Option<RenderJob>> {
        let row = sqlx::query(
            "SELECT id, project_id, status, asset_url, error_message, created_at, completed_at
             FROM render_jobs WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        row.as_ref().map(render_job_from_row).transpose().map_err(db_error)
    }

    /// Marks jobs that were still running when the process stopped as failed.
    /// Returns how many jobs were affected.
    pub async fn fail_unfinished(&self, reason: &str) -> Result<u64> {
        let result = sqlx::query(
            "UPDATE render_jobs
             SET status = 'Failed', error_message = $1, completed_at = NOW()
             WHERE status IN ('Pending', 'Processing')",
        )
        .bind(reason)
        .execute(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(result.rows_affected())
    }
}

/// Convenience for callers that need a `NotFound` when a lookup returns nothing.
pub fn require<T>(value: Option<T>, resource: &str) -> Result<T> {
    value.ok_or_else(|| AppError::not_found(resource))
}
