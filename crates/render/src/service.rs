use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};
use common::{AppError, Result, ProjectId};
use crate::job::RenderJob;

#[derive(Debug, Clone)]
pub struct RenderService {
    jobs: Arc<RwLock<HashMap<String, RenderJob>>>,
}

impl RenderService {
    pub fn new() -> Self {
        Self {
            jobs: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    pub async fn start_render(&self, project_id: ProjectId) -> Result<String> {
        let mut job = RenderJob::new(project_id);
        let job_id = job.id.clone();
        
        // Store the job
        {
            let mut jobs = self.jobs.write().await;
            jobs.insert(job_id.clone(), job);
        }
        
        // Start the render process in the background
        let jobs_clone = self.jobs.clone();
        let job_id_clone = job_id.clone();
        tokio::spawn(async move {
            Self::process_render(jobs_clone, job_id_clone).await;
        });
        
        Ok(job_id)
    }
    
    pub async fn get_job(&self, job_id: &str) -> Result<Option<RenderJob>> {
        let jobs = self.jobs.read().await;
        Ok(jobs.get(job_id).cloned())
    }
    
    async fn process_render(jobs: Arc<RwLock<HashMap<String, RenderJob>>>, job_id: String) {
        // Simulate processing time (1-2 seconds)
        let delay = Duration::from_millis(1000 + (rand::random::<u64>() % 1000));
        sleep(delay).await;
        
        // Update job status
        {
            let mut jobs_guard = jobs.write().await;
            if let Some(job) = jobs_guard.get_mut(&job_id) {
                job.mark_processing();
            }
        }
        
        // Simulate more processing time
        sleep(Duration::from_millis(500)).await;
        
        // Complete the job with a dummy URL
        {
            let mut jobs_guard = jobs.write().await;
            if let Some(job) = jobs_guard.get_mut(&job_id) {
                let dummy_url = format!("https://example.com/renders/{}.mp3", job_id);
                job.mark_completed(dummy_url);
            }
        }
    }
}

impl Default for RenderService {
    fn default() -> Self {
        Self::new()
    }
}

// Mock rand implementation for the stub
mod rand {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};
    
    pub fn random<T>() -> T 
    where
        T: From<u64>,
    {
        let mut hasher = DefaultHasher::new();
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
            .hash(&mut hasher);
        T::from(hasher.finish())
    }
}
