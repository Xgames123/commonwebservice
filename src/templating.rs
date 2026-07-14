use std::ops::Deref;

use actix_web::body::BoxBody;
use actix_web::web::Data;
use actix_web::{Responder, error::ResponseError, web::Html};
use figment::Figment;
use log::error;
use serde::Deserialize;
pub use tera;
pub use tera::Context;
use tera::Tera;
use thiserror::Error;

use crate::ExpectDisplay;

#[derive(Deserialize)]
pub struct TemplateEngineConfig {
    pub template_dir: Option<Box<str>>,
}
impl TemplateEngineConfig {
    pub fn load(figment: &Figment) -> Self {
        figment
            .extract()
            .expect_display("Failed to load TemplateEngineConfig")
    }
}

pub struct Template {
    ctx: Context,
    template: &'static str,
}

impl Template {
    pub fn render(template: &'static str, ctx: Context) -> Self {
        Template { template, ctx }
    }
}

#[derive(Error, Debug)]
pub enum TemplateError {
    #[error("Failed to render template")]
    Tera(#[from] tera::Error),
}
impl ResponseError for TemplateError {}

impl Responder for Template {
    type Body = BoxBody;
    fn respond_to(self, req: &actix_web::HttpRequest) -> actix_web::HttpResponse<Self::Body> {
        let engine = req
            .app_data::<Data<TemplateEngine>>()
            .expect_display("No template engine found");
        match engine.render(self.template, &self.ctx) {
            Ok(html) => Html::new(html).respond_to(req).map_into_boxed_body(),
            Err(e) => {
                error!("Failed to render template: {:?}", e);
                TemplateError::Tera(e).error_response()
            }
        }
    }
}

#[derive(Clone)]
pub struct TemplateEngine(Tera);
impl TemplateEngine {
    pub fn from_tera(tera: Tera) -> Self {
        Self(tera)
    }

    pub fn from_config(config: &TemplateEngineConfig, configure: impl FnOnce(&mut Tera)) -> Self {
        let template_dir = config
            .template_dir
            .as_ref()
            .map(|d| d.as_ref())
            .unwrap_or_else(|| "templates");

        let mut tera = Tera::new();
        configure(&mut tera);
        tera.load_from_glob(&format!("{}/**/*", template_dir))
            .expect_display("Failed to load tera");

        TemplateEngine::from_tera(tera)
    }
}
impl TemplateEngine {
    pub fn inner(&self) -> &Tera {
        &self.0
    }
}
impl Deref for TemplateEngine {
    type Target = Tera;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
