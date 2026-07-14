use actix_web::ResponseError;
use log::error;
use thiserror::Error;

#[derive(Error, Debug)]
#[error("Failed to access database")]
/// sqlx::Error wrapper so it can be returned from an actix handler. This also logs the error
pub struct DbError(sqlx::Error);
impl From<sqlx::Error> for DbError {
    fn from(value: sqlx::Error) -> Self {
        error!("Database error: {}", value);
        Self(value)
    }
}

// Allows the error to be returned in an actix handler
impl ResponseError for DbError {}

/// Extension trait to allow a Result<T, sqlx::Error> to be easily converted to a db error.
pub trait DbResultExt<T> {
    fn into_db(self) -> Result<T, DbError>;
}
impl<T> DbResultExt<T> for Result<T, sqlx::Error> {
    /// Convert the sqlx error into a database error that can will get logged and be returned by actix
    fn into_db(self) -> Result<T, DbError> {
        self.map_err(|e| e.into())
    }
}
