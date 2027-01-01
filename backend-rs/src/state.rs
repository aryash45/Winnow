use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::domain::signal::Signal;
use crate::persistence::SignalRepository;

#[derive(Clone)]
pub struct AppState {
    pub api_token: Arc<str>,
    pub signals: Arc<RwLock<HashMap<Uuid, Signal>>>,
    pub signal_repository: Option<SignalRepository>,
}

impl AppState {
    pub fn new(api_token: impl Into<Arc<str>>) -> Self {
        Self {
            api_token: api_token.into(),
            ..Self::default()
        }
    }

    pub async fn from_config(config: &AppConfig) -> Result<Self, sqlx::Error> {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect(&config.database_url)
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        sqlx::query(
            "INSERT INTO organizations (id, name) VALUES ($1, $2)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(config.organization_id)
        .bind("Winnow workspace")
        .execute(&pool)
        .await?;

        Ok(Self {
            api_token: config.api_token.clone().into(),
            signal_repository: Some(SignalRepository::new(pool, config.organization_id)),
            ..Self::default()
        })
    }

    pub async fn save_signal(&self, signal: &Signal) -> Result<(), sqlx::Error> {
        if let Some(repository) = &self.signal_repository {
            repository.create(signal).await
        } else {
            self.signals.write().await.insert(signal.id, signal.clone());
            Ok(())
        }
    }

    pub async fn load_signal(&self, id: Uuid) -> Result<Option<Signal>, sqlx::Error> {
        if let Some(repository) = &self.signal_repository {
            repository.get(id).await
        } else {
            Ok(self.signals.read().await.get(&id).cloned())
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            api_token: Arc::from("test-token"),
            signals: Arc::new(RwLock::new(HashMap::new())),
            signal_repository: None,
        }
    }
}
