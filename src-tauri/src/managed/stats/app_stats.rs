use super::PlansStats;

#[derive(Default)]
pub struct AppStats {
    plans: PlansStats,
}

impl AppStats {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn plans(&self) -> &PlansStats {
        &self.plans
    }
}