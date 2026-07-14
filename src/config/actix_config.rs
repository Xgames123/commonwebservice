use figment::Figment;
use log::info;
use serde::Deserialize;
use std::net::SocketAddr;

use std::fmt;

use actix_http::{Request, Response};
use actix_service::IntoServiceFactory;
use actix_web::{
    Error as WebError, HttpServer,
    body::MessageBody,
    dev::{AppConfig, ServiceFactory},
};

use crate::ExpectDisplay;

#[derive(Debug, Deserialize)]
pub struct ActixConfig {
    pub addr: SocketAddr,
}
impl ActixConfig {
    pub fn load(figment: &Figment) -> Self {
        figment
            .extract()
            .expect_display("Failed to load ActixConfig")
    }
}

pub trait HttpServerExt {
    fn configure(self, config: ActixConfig) -> Self;
}
impl<F, I, S, B> HttpServerExt for HttpServer<F, I, S, B>
where
    F: Fn() -> I + Send + Clone + 'static,
    I: IntoServiceFactory<S, Request>,
    S: ServiceFactory<Request, Config = AppConfig> + 'static,
    S::Error: Into<WebError> + 'static,
    S::InitError: fmt::Debug,
    S::Response: Into<Response<B>> + 'static,
    S::Future: 'static,
    B: MessageBody + 'static,
{
    fn configure(self, config: ActixConfig) -> Self {
        info!("Binding to {}", config.addr);
        self.bind(config.addr).expect("Failed to bind address")
    }
}
