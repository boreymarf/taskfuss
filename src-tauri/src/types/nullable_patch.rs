use serde::{Deserialize, Serialize};
use specta::Type;

/// An enum used in domain entities that update data, e.g. [`crate::domain::UpdateQuestState`].
/// Shows how a property should be updated.
#[derive(Serialize, Deserialize, Type, Debug, Clone, Default)]
pub enum NullablePatch<T> {
    #[default]
    Unchanged,
    Clear,
    Set(T),
}