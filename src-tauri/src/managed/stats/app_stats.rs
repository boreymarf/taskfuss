use super::PlanStats;

#[derive(Default)]
pub struct AppStats {
    plan: PlanStats,
}

impl AppStats {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn plan(&self) -> &PlanStats {
        &self.plan
    }
}