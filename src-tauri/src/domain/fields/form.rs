// domain/form.rs
use serde_json::Value;
use std::collections::{HashMap, HashSet};

use crate::domain::fields::{Field, FieldSchema, FieldValue};
use crate::errors::{FieldValueError, FormError};

/// Validates raw frontend input against an ordered list of fields.
///
/// Returns a dictionary of validated values on success, keyed by each field's
/// id. Unknown keys in `values` are rejected; missing keys are treated as
/// `null` and validated by the field's own rules.
///
/// Field ids must be unique within `fields`; a duplicate is rejected with
/// [`FormError::DuplicateFieldId`].
pub fn validate_form(
    fields: &[Field],
    values: &Value,
) -> Result<HashMap<String, FieldValue>, FormError> {
    let null = Value::Null;
    let mut out = HashMap::with_capacity(fields.len()); // Ok
    let mut errors = HashMap::new(); // Err

    // Is this even an object.
    let obj = values.as_object().ok_or(FormError::NotAnObject)?;

    // Ids must be unique
    // TODO: Later make sure it works with recursive fields
    let mut seen = HashSet::with_capacity(fields.len());
    for field in fields {
        let id = field.id();
        if !seen.insert(id) {
            return Err(FormError::DuplicateFieldId { id: id.to_string() });
        }
    }

    // Reject unknown fields. Should never happen, but who knows.
    for key in obj.keys() {
        if !fields.iter().any(|f| f.id() == key.as_str()) {
            return Err(FormError::UnknownField { key: key.clone() });
        }
    }

    // Just validate.
    for field in fields {
        let id = field.id();
        let raw = obj.get(id).unwrap_or(&null);
        match field.validate_value(raw) {
            Ok(v) => {
                out.insert(id.to_string(), v);
            }
            Err(e) => {
                errors.insert(id.to_string(), e);
            }
        }
    }

    if errors.is_empty() {
        Ok(out)
    } else {
        Err(FormError::Invalid(errors))
    }
}