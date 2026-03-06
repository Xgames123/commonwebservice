use std::fmt::Display;

use actix_web::{
    Error,
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
};
pub use figment;
pub use tracing;
use tracing::Span;
use tracing_actix_web::{DefaultRootSpanBuilder, RootSpanBuilder};

#[cfg(feature = "templating")]
pub mod templating;

#[cfg(feature = "db")]
pub mod db;

#[cfg(feature = "metrics")]
pub mod lmetrics;

pub mod config;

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

pub struct CommonRootSpanBuilder;

impl RootSpanBuilder for CommonRootSpanBuilder {
    fn on_request_start(request: &ServiceRequest) -> Span {
        let http_route: std::borrow::Cow<'static, str> = request
            .match_pattern()
            .map(Into::into)
            .unwrap_or_else(|| "default".into());
        let http_method = request.method().as_str();
        let req_id = tracing_actix_web::root_span_macro::private::get_request_id(request);
        tracing::info_span!(
            "http req",
            http.method = %http_method,
            http.route = %http_route,
            http.status_code = tracing::field::Empty,
            otel.status_code = tracing::field::Empty,
            trace_id = tracing::field::Empty,
            request_id = %req_id,
            exception.message = tracing::field::Empty,
            // Not proper OpenTelemetry, but their terminology is fairly exception-centric
            exception.details = tracing::field::Empty,
        )
    }

    fn on_request_end<B: MessageBody>(span: Span, outcome: &Result<ServiceResponse<B>, Error>) {
        DefaultRootSpanBuilder::on_request_end(span, outcome);
    }
}
