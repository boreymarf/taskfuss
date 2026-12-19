use std::path::Path;
use std::sync::Arc;

use uuid::Uuid;

use crate::errors::AppError;

use super::{PlanRuntime, RunningPlans};

pub struct PlanManager {
    running: Arc<RunningPlans>,
}

impl PlanManager {
    pub fn new() -> Self {
        Self {
            running: Arc::new(RunningPlans::new()),
        }
    }

    pub fn running(&self) -> &RunningPlans {
        &self.running
    }

    pub fn create_runtime(
        &self,
        plan_id: &str,
        path: &Path,
    ) -> Result<Arc<PlanRuntime>, AppError> {
        let id = Uuid::now_v7();
        let rt = Arc::new(PlanRuntime::load(
            id,
            plan_id.to_string(),
            path,
            Arc::clone(&self.running),
        )?);
        self.running.insert(id, &rt);
        Ok(rt)
    }
}

impl Default for PlanManager {
    fn default() -> Self {
        Self::new()
    }
}
