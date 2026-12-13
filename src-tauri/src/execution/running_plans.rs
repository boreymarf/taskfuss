use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};

use uuid::Uuid;

use super::PlanRuntime;

#[derive(Default)]
pub struct RunningPlans {
    inner: Mutex<HashMap<Uuid, Weak<PlanRuntime>>>,
}

impl RunningPlans {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn insert(&self, id: Uuid, rt: &Arc<PlanRuntime>) {
        self.inner.lock().unwrap().insert(id, Arc::downgrade(rt));
    }

    pub(crate) fn remove(&self, id: Uuid) {
        self.inner.lock().unwrap().remove(&id);
    }

    pub fn list(&self) -> Vec<(Uuid, String, PathBuf)> {
        let weaks: Vec<(Uuid, Weak<PlanRuntime>)> = {
            let reg = self.inner.lock().unwrap();
            reg.iter().map(|(id, w)| (*id, w.clone())).collect()
        };

        weaks
            .into_iter()
            .filter_map(|(id, w)| {
                w.upgrade()
                    .map(|rt| (id, rt.plan_id().to_string(), rt.path().to_owned()))
            })
            .collect()
    }
}
