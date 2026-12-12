use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum HookName {
    OnQuestCreate,
    OnRecordCreate,
    GetSettingsFields,
}

impl HookName {
    pub const ALL: &'static [HookName] = &[
        HookName::OnQuestCreate,
        HookName::OnRecordCreate,
        HookName::GetSettingsFields,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::OnQuestCreate => "on_quest_create",
            Self::OnRecordCreate => "on_record_create",
            Self::GetSettingsFields => "get_settings_fields",
        }
    }
}

impl std::fmt::Display for HookName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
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
