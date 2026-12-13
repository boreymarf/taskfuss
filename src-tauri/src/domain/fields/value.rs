use serde::Serialize;

use crate::domain::FieldSchema;
use crate::execution::PlanRuntime;

/// Validated value produced by a single field.
///
/// The frontend receives field definitions as an ordered array of schemas,
/// each carrying its own id so the declaration order survives serialization:
///
/// ```json
/// [
///   {
///     "type": "str",
///     "id": "display_name",
///     "required": true,
///     "label": "Display name",
///     "max_length": 64
///   },
///   {
///     "type": "int",
///     "id": "max_uses",
///     "required": false,
///     "label": "Max uses",
///     "min": 0
///   }
/// ]
/// ```
///
/// The frontend returns user input keyed by those ids:
///
/// ```json
/// {
///   "display_name": "My quest",
///   "max_uses": 3
/// }
/// ```
///
/// Each entry is then passed through the matching field's
/// [`FieldSchema::validate_value`], which either produces a value or an error
/// for the frontend. The results are collected into a dictionary of
/// `FieldValue`s and forwarded to the plan through [`PlanRuntime`] parameters,
/// preserving the same keyed format.
///
/// [`None`] inside a variant means the user left the field empty (only valid
/// when the schema is not `required`).
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum FieldValue {
    Str(Option<String>),
    Int(Option<i32>),
}