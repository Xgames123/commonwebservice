use std::{any::type_name, fmt::Display, net::SocketAddr, str::FromStr};

use figment::{
    Figment,
    providers::{Format, Json},
};
use serde::Deserialize;
use tracing::info;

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

#[derive(Deserialize)]
pub struct StandardConfig {
    pub www_dir: String,
    pub addr: SocketAddr,
}

pub fn load_default() -> Figment {
    let config = parse_env_var("CONFIG_FILE").unwrap_or_else(|| "app.json".to_string());
    let profile = parse_env_var("CONFIG_PROFILE").unwrap_or_else(|| "debug".to_string());
    info!("Loaded '{}' with profile: {}", config, profile);
    Figment::from(Json::file(config).nested()).select(profile)
}
