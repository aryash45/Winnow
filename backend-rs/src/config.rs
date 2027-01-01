use std::{env, net::IpAddr, str::FromStr};

use uuid::Uuid;

use crate::error::ConfigError;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: IpAddr,
    pub port: u16,
    pub api_token: String,
    pub database_url: String,
    pub organization_id: Uuid,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let host = env::var("BRANDMELD_HOST")
            .unwrap_or_else(|_| "0.0.0.0".to_owned())
            .parse()
            .map_err(|source| ConfigError::InvalidHost { source })?;
        let port = env::var("PORT")
            .or_else(|_| env::var("BRANDMELD_PORT"))
            .unwrap_or_else(|_| "8081".to_owned())
            .parse()
            .map_err(|source| ConfigError::InvalidPort { source })?;
        let api_token = env::var("BRANDMELD_API_TOKEN")
            .ok()
            .filter(|token| !token.trim().is_empty())
            .ok_or(ConfigError::MissingApiToken)?;
        let database_url = env::var("DATABASE_URL")
            .ok()
            .filter(|url| !url.trim().is_empty())
            .ok_or(ConfigError::MissingDatabaseUrl)?;
        let organization_id = env::var("BRANDMELD_ORGANIZATION_ID")
            .map_err(|_| ConfigError::MissingOrganizationId)?
            .parse()
            .map_err(|source| ConfigError::InvalidOrganizationId { source })?;

        Ok(Self {
            host,
            port,
            api_token,
            database_url,
            organization_id,
        })
    }
}

#[allow(dead_code)]
fn _type_checks() {
    let _ = IpAddr::from_str("127.0.0.1");
}
