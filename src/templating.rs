use std::ops::Deref;

use actix_web::body::BoxBody;
use actix_web::web::Data;
use actix_web::{Responder, error::ResponseError, web::Html};
pub use tera;
pub use tera::Context;
use tera::Tera;
use thiserror::Error;
use tracing::error;

use crate::ExpectDisplay;
use crate::config::StandardConfig;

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

#[macro_export]
macro_rules! context {
    (___private___ $ctx:ident, $var:ident:$value:expr) => {
        $ctx.insert(stringify!($var), $value);
    };

    (___private___ $ctx:ident, $var:ident) => {
        $ctx.insert(stringify!($var), &$var);
    };

    ($($var:ident$(:$value:expr)?),*) => {{
        let mut ctx = $crate::templating::Context::new();
        $(
            context!(___private___ ctx, $var$(:$value)?);
        )*
        ctx
    }};
}

#[derive(Clone)]
pub struct TemplateEngine(Tera);
impl TemplateEngine {
    pub fn new(path: &str, configure: impl FnOnce(&mut Tera)) -> Self {
        let mut tera = Tera::new(path).expect_display("Failed to load tera");
        tera.autoescape_on(vec![".html.tera", ".svg.tera"]);
        configure(&mut tera);
        TemplateEngine(tera)
    }

    pub fn from_config(config: &StandardConfig, configure: impl FnOnce(&mut Tera)) -> Self {
        TemplateEngine::new(
            &format!("{}/templates/**/*.tera", config.www_dir),
            configure,
        )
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
