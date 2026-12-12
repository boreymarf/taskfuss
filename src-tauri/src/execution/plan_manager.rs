use std::path::Path;
use std::sync::Arc;

use uuid::Uuid;

use crate::errors::AppError;
use crate::managed::PlanStats;
use crate::managed::PlanRegistry;

use super::{PlanRuntime, RunningPlans};

pub struct PlanManager {
    plans: Arc<PlanRegistry>,
    running: Arc<RunningPlans>,
    stats: Arc<PlanStats>,
}

impl PlanManager {
    pub fn new(plans: Arc<PlanRegistry>, stats: Arc<PlanStats>) -> Self {
        Self {
            plans,
            running: Arc::new(RunningPlans::new()),
            stats,
        }
    }

    pub fn plans(&self) -> &PlanRegistry { &self.plans }
    pub fn running(&self) -> &RunningPlans { &self.running }
    pub fn stats(&self) -> &PlanStats { &self.stats }

    pub fn create_runtime(&self, path: &Path) -> Result<Arc<PlanRuntime>, AppError> {
        let id = Uuid::new_v4();
        let rt = Arc::new(PlanRuntime::load(
            id,
            path,
            Arc::clone(&self.stats),
            Arc::clone(&self.running),
        )?);
        self.running.insert(id, &rt);
        Ok(rt)
    }

    pub fn create_runtime_for(&self, plan_id: &str) -> Result<Arc<PlanRuntime>, AppError> {
        let plan = self.plans.get(plan_id).ok_or_else(|| AppError::PlanNotFound {
            plan_id: plan_id.to_owned(),
        })?;
        let entry_path = plan.path.join(&plan.entry);
        self.create_runtime(&entry_path)
    }
}