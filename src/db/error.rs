use actix_web::ResponseError;
use log::error;
use serde::Serialize;
use std::panic::Location;
use thiserror::Error;

#[derive(Error, Debug)]
#[error("Failed to access database")]
/// sqlx::Error wrapper so it can be returned from an actix handler. This also logs the error
pub struct DbError(sqlx::Error);
impl DbError {
    #[track_caller]
    pub fn new(error: sqlx::Error) -> Self {
        Self::new_with_location(error, Location::caller())
    }

    /// Creates a new DbError from an sqlx error and logs it with the provided source code location.
    pub fn new_with_location(error: sqlx::Error, location: &Location<'_>) -> Self {
        error!("Database error generated at {}: {}", location, error);
        Self(error)
    }
}

impl From<sqlx::Error> for DbError {
    #[track_caller]
    fn from(value: sqlx::Error) -> Self {
        Self::new(value)
    }
}

/// Allow the database error to be converted to json.
impl Serialize for DbError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_string().serialize(serializer)
    }
}

// Allows the error to be returned in an actix handler
impl ResponseError for DbError {}

/// Extension trait to allow a Result<T, sqlx::Error> to be easily converted to a db error.
pub trait DbResultExt<T> {
    fn into_db(self) -> Result<T, DbError>;
}
impl<T> DbResultExt<T> for Result<T, sqlx::Error> {
    /// Convert the sqlx error into a database error that will get logged
    /// and can be used with actix::Result.
    #[track_caller]
    fn into_db(self) -> Result<T, DbError> {
        let loc = Location::caller();
        self.map_err(|e| DbError::new_with_location(e, loc))
    }
}
