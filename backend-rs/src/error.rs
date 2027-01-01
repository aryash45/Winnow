use std::{net::AddrParseError, num::ParseIntError};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("BRANDMELD_API_TOKEN is required")]
    MissingApiToken,
    #[error("DATABASE_URL is required")]
    MissingDatabaseUrl,
    #[error("BRANDMELD_ORGANIZATION_ID is required")]
    MissingOrganizationId,
    #[error("invalid BRANDMELD_ORGANIZATION_ID: {source}")]
    InvalidOrganizationId { source: uuid::Error },
    #[error("invalid BRANDMELD_HOST: {source}")]
    InvalidHost { source: AddrParseError },
    #[error("invalid BRANDMELD_PORT: {source}")]
    InvalidPort { source: ParseIntError },
}
