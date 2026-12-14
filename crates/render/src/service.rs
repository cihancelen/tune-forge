use std::sync::Arc;

use common::{AppError, ProjectId, RenderJobId, Result};
use domain::entities::RenderJob;
use infra::{
    AssetRepository, ClipRepository, ProjectRepository, RenderJobRepository, StorageService,
    TrackRepository,
};

use crate::synth;

/// Renders projects to WAV in the background. Jobs are stored in the database
/// and the audio in object storage, so both survive an API restart.
#[derive(Clone)]
pub struct RenderService {
    jobs: Arc<RenderJobRepository>,
    projects: Arc<ProjectRepository>,
    tracks: Arc<TrackRepository>,
    clips: Arc<ClipRepository>,
    assets: Arc<AssetRepository>,
    storage: Arc<StorageService>,
}

fn storage_key(job_id: RenderJobId) -> String {
    format!("renders/{job_id}.wav")
}

impl RenderService {
    pub fn new(
        jobs: Arc<RenderJobRepository>,
        projects: Arc<ProjectRepository>,
        tracks: Arc<TrackRepository>,
        clips: Arc<ClipRepository>,
        assets: Arc<AssetRepository>,
        storage: Arc<StorageService>,
    ) -> Self {
        Self { jobs, projects, tracks, clips, assets, storage }
    }

    /// Jobs left running by a previous process can never finish; fail them.
    pub async fn recover_interrupted_jobs(&self) -> Result<()> {
        let failed = self.jobs.fail_unfinished("Interrupted by a server restart").await?;
        if failed > 0 {
            tracing::warn!("Marked {failed} interrupted render job(s) as failed");
        }
        Ok(())
    }

    pub async fn start_render(&self, project_id: ProjectId) -> Result<RenderJob> {
        let job = RenderJob::new(project_id);
        self.jobs.create(&job).await?;

        let service = self.clone();
        let mut background_job = job.clone();
        tokio::spawn(async move {
            match service.process(&mut background_job).await {
                Ok(asset_url) => background_job.mark_completed(asset_url),
                Err(e) => {
                    tracing::warn!("Render job {} failed: {e}", background_job.id);
                    let message = match e {
                        AppError::Validation(message) => message,
                        _ => "Rendering failed".to_string(),
                    };
                    background_job.mark_failed(message);
                }
            }
            if let Err(e) = service.jobs.update(&background_job).await {
                tracing::error!("Could not save render job {}: {e}", background_job.id);
            }
        });

        Ok(job)
    }

    async fn process(&self, job: &mut RenderJob) -> Result<String> {
        job.mark_processing();
        self.jobs.update(job).await?;

        let project = self
            .projects
            .find_by_id(job.project_id)
            .await?
            .ok_or_else(|| AppError::not_found("project"))?;

        let mut tracks = Vec::new();
        for track in self.tracks.find_by_project_id(project.id).await? {
            let clips = self.clips.find_by_track_id(track.id).await?;
            tracks.push((track, clips));
        }

        // Synthesis is CPU-bound; keep it off the async workers.
        let audio = tokio::task::spawn_blocking(move || synth::render_project(&project, &tracks))
            .await
            .map_err(|e| AppError::internal(format!("Render task panicked: {e}")))??;

        self.storage
            .upload_file(&storage_key(job.id), audio.wav, "audio/wav")
            .await?;

        let asset_url = format!("/render-jobs/{}/audio", job.id);
        self.assets
            .create(job.project_id, "audio", &asset_url, Some(audio.duration_secs.round() as i32))
            .await?;

        Ok(asset_url)
    }

    pub async fn get_job(&self, job_id: RenderJobId) -> Result<Option<RenderJob>> {
        self.jobs.find_by_id(job_id).await
    }

    /// Returns the rendered WAV bytes of a completed job.
    pub async fn get_audio(&self, job_id: RenderJobId) -> Result<Vec<u8>> {
        self.storage.download_file(&storage_key(job_id)).await
    }
}
