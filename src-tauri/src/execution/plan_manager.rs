use std::path::Path;
use std::sync::Arc;

use uuid::Uuid;

use crate::errors::AppError;
use crate::managed::PlansStats;

use super::{PlanRuntime, RunningPlans};

pub struct PlanManager {
    running: Arc<RunningPlans>,
    stats: Arc<PlansStats>,
}

impl PlanManager {
    pub fn new(stats: Arc<PlansStats>) -> Self {
        Self {
            running: Arc::new(RunningPlans::new()),
            stats,
        }
    }

    pub fn running(&self) -> &RunningPlans { &self.running }
    pub fn stats(&self) -> &PlansStats { &self.stats }

    pub fn create_runtime(&self, path: &Path) -> Result<Arc<PlanRuntime>, AppError> {
        let id = Uuid::now_v7();
        let rt = Arc::new(PlanRuntime::load(
            id,
            path,
            Arc::clone(&self.stats),
            Arc::clone(&self.running),
        )?);
        self.running.insert(id, &rt);
        Ok(rt)
    }
}