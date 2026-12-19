use diesel::prelude::*;

use crate::db::{hook_stats_sessions, sessions};

#[derive(Queryable, Selectable, Clone, Debug)]
#[diesel(table_name = hook_stats_sessions)]
pub struct PlanHookStatsSessionRow {
    pub session_id: i32,
    pub plan_id: String,
    pub hook: String,
    pub calls: i64,
    pub errors: i64,
    pub total_duration_ns: i64,
}

#[derive(Insertable, Clone, Debug)]
#[diesel(table_name = hook_stats_sessions)]
pub struct NewPlanHookStatsSession<'a> {
    pub session_id: i32,
    pub plan_id: &'a str,
    pub hook: &'a str,
    pub calls: i64,
    pub errors: i64,
    pub total_duration_ns: i64,
}
