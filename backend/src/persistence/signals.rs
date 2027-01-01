use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::signal::{Signal, SignalKind, SignalSource};

#[derive(Debug, Clone)]
pub struct SignalRepository {
    pool: PgPool,
    organization_id: Uuid,
}

#[derive(Debug, FromRow)]
struct SignalRow {
    id: Uuid,
    source: String,
    kind: String,
    title: String,
    body: String,
    repository: Option<String>,
    version: Option<String>,
    created_at_epoch_seconds: i64,
}

impl SignalRepository {
    pub fn new(pool: PgPool, organization_id: Uuid) -> Self {
        Self {
            pool,
            organization_id,
        }
    }

    pub async fn create(&self, signal: &Signal) -> Result<(), sqlx::Error> {
        let mut transaction = self.pool.begin().await?;
        set_tenant_context(&mut transaction, self.organization_id).await?;

        sqlx::query(
            "INSERT INTO signals
                (id, organization_id, source, kind, title, body, repository, version, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, to_timestamp($9))",
        )
        .bind(signal.id)
        .bind(self.organization_id)
        .bind(signal.source.as_db_value())
        .bind(signal.kind.as_db_value())
        .bind(&signal.title)
        .bind(&signal.body)
        .bind(&signal.repository)
        .bind(&signal.version)
        .bind(signal.created_at_epoch_seconds as f64)
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Signal>, sqlx::Error> {
        let mut transaction = self.pool.begin().await?;
        set_tenant_context(&mut transaction, self.organization_id).await?;

        let row = sqlx::query_as::<_, SignalRow>(
            "SELECT id, source, kind, title, body, repository, version,
                    EXTRACT(EPOCH FROM created_at)::BIGINT AS created_at_epoch_seconds
             FROM signals
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(row.and_then(SignalRow::into_signal))
    }
}

async fn set_tenant_context(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    organization_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT set_config('app.organization_id', $1, true)")
        .bind(organization_id.to_string())
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

impl SignalRow {
    fn into_signal(self) -> Option<Signal> {
        Some(Signal {
            id: self.id,
            source: SignalSource::from_db_value(&self.source)?,
            kind: SignalKind::from_db_value(&self.kind)?,
            title: self.title,
            body: self.body,
            repository: self.repository,
            version: self.version,
            created_at_epoch_seconds: u64::try_from(self.created_at_epoch_seconds).ok()?,
        })
    }
}
