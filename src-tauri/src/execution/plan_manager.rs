use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

use super::{PlanRuntime, RunningPlans};
use crate::domain::Plan;
use crate::errors::AppError;

pub struct PlanRuntimeManager {
    running: Arc<RunningPlans>,
}

impl PlanRuntimeManager {
    pub fn new() -> Self {
        Self {
            running: Arc::new(RunningPlans::new()),
        }
    }

    pub fn running(&self) -> &RunningPlans {
        &self.running
    }

    pub fn create_runtime(&self, plan: &Plan) -> Result<Arc<PlanRuntime>, AppError> {
        let id = Uuid::now_v7();
        let entry_path = Path::new(&plan.path).join(&plan.entry);
        let rt = Arc::new(PlanRuntime::load(
            id,
            plan.id.clone(),
            &entry_path,
            Arc::clone(&self.running),
        )?);
        self.running.insert(id, &rt);
        Ok(rt)
    }
}

impl Default for PlanRuntimeManager {
    fn default() -> Self {
        Self::new()
    }
}
