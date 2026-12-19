use chrono::NaiveDateTime;
use diesel::prelude::*;

use crate::{db::plans, domain::PlanLanguage};

use super::permissions::PlanPermissions;

/// A plan: a Lua/Luau mini-application that defines how quests behave.
///
/// A plan is the user-facing extension unit. It ships as a folder containing a
/// manifest and Lua/Luau source; quests are created from plans, and the plan
/// decides how a quest works. Think of it as a small app packaged for the
/// todo-list domain.
///
/// Plans are discovered and registered by [`PlanRegistry`](crate::managed::PlanRegistry),
/// which rejects duplicate ids.
#[derive(serde::Serialize, specta::Type, Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = plans)]
pub struct Plan {
    /// Unique identifier, conventionally `"author.name"`.
    ///
    /// Uniqueness is enforced by [`PlanRegistry`](crate::managed::PlanRegistry).
    pub id: String,
    /// Human-readable name from the plan manifest.
    pub name: String,
    /// Author name from the plan manifest.
    pub author: String,
    /// Internal version of the plan, intended for plan developers.
    /// Version selection is not implemented yet.
    pub version: String,
    /// Entry file of the plan, relative to the plan root folder.
    /// This is the file the Lua interpreter starts from.
    pub entry: String,
    /// Path to the plan folder.
    /// For plans embedded in the binary, the representation is not decided yet.
    pub path: String,
    /// Language the plan is written in (Lua or Luau).
    pub language: PlanLanguage,
    /// Extra permissions the plan requires to run.
    pub permissions: PlanPermissions,
}

#[derive(Debug, Insertable, AsChangeset)]
#[diesel(table_name = plans)]
pub struct NewPlan {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub entry: String,
    pub path: String,
    #[diesel(serialize_as = String)]
    pub language: PlanLanguage,
    #[diesel(serialize_as = String)]
    pub permissions: PlanPermissions,
}
