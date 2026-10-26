use std::fmt::Display;

pub use figment;

#[cfg(feature = "templating")]
pub mod templating;

#[cfg(feature = "sqlx_postgres")]
pub mod db;

#[cfg(feature = "metrics")]
pub mod lmetrics;

pub mod config;
pub mod id;

pub trait ExpectDisplay<T> {
    /// Like expect but displays the error message with the Display trait.
    fn expect_display(self, message: &str) -> T;
}
impl<T, E: Display> ExpectDisplay<T> for Result<T, E> {
    /// Like expect but displays the error message with the Display trait.
    #[track_caller]
    fn expect_display(self, message: &str) -> T {
        match self {
            Ok(v) => v,
            Err(e) => {
                panic!("{}:\n{}\n", message, e);
            }
        }
    }
}

impl<T> ExpectDisplay<T> for Option<T> {
    /// Like expect but displays the error message with the Display trait.
    #[track_caller]
    fn expect_display(self, message: &str) -> T {
        match self {
            Some(t) => t,
            None => {
                panic!("{}", message);
            }
        }
    }
}
