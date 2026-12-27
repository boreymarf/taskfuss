use serde::Serialize;
use thiserror::Error;

use super::PlanError;
use crate::db::DbError;
use crate::errors::{FieldValueError, FieldValidationError, QuestError};
use crate::execution::PlanRuntimeError;

#[derive(specta::Type, Debug, Error, Serialize)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
pub enum AppError {
    #[error(transparent)]
    Plan(#[from] PlanError),

    #[error(transparent)]
    Quest(#[from] QuestError),

    #[error(transparent)]
    Db(#[from] DbError),

    #[error(transparent)]
    PlanRuntime(#[from] PlanRuntimeError),

    #[error(transparent)]
    Form(#[from] FieldValidationError),

    #[error("serialization error: {0}")]
    Serialization(String),

    // catch-all for anything that isn't a domain error
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<diesel::result::Error> for AppError {
    fn from(e: diesel::result::Error) -> Self {
        DbError::Diesel(e).into()
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Serialization(e.to_string())
    }
}