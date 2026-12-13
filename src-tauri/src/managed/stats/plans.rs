use std::{collections::HashMap, sync::atomic::{AtomicU64, Ordering}};

use serde::Serialize;

use crate::domain::HookName;

pub struct PlansStats {
    hooks: HashMap<HookName, HookStats>,
}

impl PlansStats {
    pub fn new() -> Self {
        let hooks = HookName::ALL
            .iter()
            .copied()
            .map(|h| (h, HookStats::default()))
            .collect();

        Self {
            hooks,
        }
    }

    pub fn hooks(&self) -> &HashMap<HookName, HookStats> {
        &self.hooks
    }
    pub fn hook(&self, name: HookName) -> &HookStats {
        &self.hooks[&name]
    }

    pub fn hook_snapshots(&self) -> Vec<HookStatsSnapshot> {
        self.hooks
            .iter()
            .map(|(hook, s)| HookStatsSnapshot {
                hook: *hook,
                calls: s.calls(),
                errors: s.errors(),
                total_duration_ns: s.total_duration_ns(),
            })
            .collect()
    }
}

impl Default for PlansStats {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct HookStatsSnapshot {
    pub hook: HookName,
    pub calls: u64,
    pub errors: u64,
    pub total_duration_ns: u64,
}

#[derive(Default)]
pub struct HookStats {
    calls: AtomicU64,
    errors: AtomicU64,
    total_duration_ns: AtomicU64,
}

impl HookStats {
    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::Relaxed)
    }
    pub fn errors(&self) -> u64 {
        self.errors.load(Ordering::Relaxed)
    }
    pub fn total_duration_ns(&self) -> u64 {
        self.total_duration_ns.load(Ordering::Relaxed)
    }

    pub fn inc_calls(&self) {
        self.calls.fetch_add(1, Ordering::Relaxed);
    }
    pub fn inc_errors(&self) {
        self.errors.fetch_add(1, Ordering::Relaxed);
    }
    pub fn add_duration_ns(&self, ns: u64) {
        self.total_duration_ns.fetch_add(ns, Ordering::Relaxed);
    }
}
