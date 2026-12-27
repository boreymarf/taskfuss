use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;

use crate::domain::fields::{Field, FieldSchema, FieldValue};
use crate::errors::FieldValidationError;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(transparent)]
pub struct Fields(Vec<Field>);

impl Fields {
    pub fn new(fields: Vec<Field>) -> Self {
        Self(fields)
    }

    pub fn as_slice(&self) -> &[Field] {
        &self.0
    }
    pub fn into_vec(self) -> Vec<Field> {
        self.0
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Validate raw input values against these field definitions.
    ///
    /// Returns a dictionary of validated values on success, keyed by each field's
    /// id. Unknown keys in `values` are rejected, missing keys are treated as
    /// `null` and validated by the field's own rules.
    ///
    /// Field ids must be unique within `self`; a duplicate is rejected with
    /// [`FormError::DuplicateFieldId`].
    pub fn validate(&self, values: &Value) -> Result<HashMap<String, FieldValue>, FieldValidationError> {
        let null = Value::Null;
        let mut out = HashMap::with_capacity(self.0.len());
        let mut errors = HashMap::new();

        // Is this even an object.
        let obj = values.as_object().ok_or(FieldValidationError::NotAnObject)?;

        // Ids must be unique
        // TODO: Later make sure it works with recursive fields
        let mut seen = HashSet::with_capacity(self.0.len());
        for field in &self.0 {
            let id = field.id();
            if !seen.insert(id) {
                return Err(FieldValidationError::DuplicateFieldId { id: id.to_string() });
            }
        }

        // Reject unknown fields. Should never happen, but who knows.
        for key in obj.keys() {
            if !self.0.iter().any(|f| f.id() == key.as_str()) {
                return Err(FieldValidationError::UnknownField { key: key.clone() });
            }
        }

        // Just validate.
        for field in &self.0 {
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
            Err(FieldValidationError::Invalid(errors))
        }
    }
}

impl Deref for Fields {
    type Target = [Field];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<Vec<Field>> for Fields {
    fn from(v: Vec<Field>) -> Self {
        Self(v)
    }
}

impl From<Fields> for Vec<Field> {
    fn from(f: Fields) -> Self {
        f.0
    }
}

impl Default for Fields {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl AsRef<[Field]> for Fields {
    fn as_ref(&self) -> &[Field] {
        &self.0
    }
}
