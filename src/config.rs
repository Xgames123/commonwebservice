use std::{any::type_name, fmt::Display, net::SocketAddr, str::FromStr};

use figment::{
    Figment,
    providers::{Env, Format, Json},
};
use serde::Deserialize;

use crate::ExpectDisplay;

pub fn parse_env_var<E: Display, T: FromStr<Err = E>>(name: &str) -> Option<T> {
    match std::env::var(name) {
        Ok(v) if v.trim().len() == 0 => {
            return None;
        }
        Ok(v) => match T::from_str(&v) {
            Ok(v) => Some(v),
            Err(e) => panic!(
                "Failed to parse env var as {} {}: {}",
                type_name::<T>(),
                name,
                e
            ),
        },
        Err(std::env::VarError::NotPresent) => None,
        Err(e) => panic!("Failed to parse env var as string {}: {}", name, e),
    }
}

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

pub fn load(configure: impl FnOnce(Figment) -> Figment) -> Figment {
    let config_file = parse_env_var("CONFIG_FILE").unwrap_or_else(|| "app.json".to_string());
    let config_file = config_file.trim();

    let profile = parse_env_var("CONFIG_PROFILE").unwrap_or_else(|| "debug".to_string());
    let profile = profile.trim();

    // Env vars are dangerous. Only use trusted variables or prefixed
    let figment = Figment::from(Json::file(config_file).nested())
        .select(profile)
        .join(Env::raw().only(&["DATABASE_URL"]))
        .join(Env::prefixed("CONFIG_"));

    configure(figment)
}

pub fn load_default() -> Figment {
    load(|f| f)
}
