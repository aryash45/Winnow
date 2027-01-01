use sqlx::PgPool;
use uuid::Uuid;

use brandmeld_api::{
    domain::signal::{CreateSignalRequest, SignalKind, SignalSource},
    persistence::SignalRepository,
};

#[sqlx::test(migrations = "./migrations")]
#[ignore = "requires DATABASE_URL and PostgreSQL"]
async fn signal_repository_isolates_organisations(pool: PgPool) {
    let organisation_a = Uuid::new_v4();
    let organisation_b = Uuid::new_v4();
    create_organisation(&pool, organisation_a).await;
    create_organisation(&pool, organisation_b).await;

    let signal = CreateSignalRequest {
        source: SignalSource::GithubRelease,
        kind: SignalKind::NewRelease,
        title: "Payments v2".to_owned(),
        body: "Scoped tokens are now available.".to_owned(),
        repository: Some("acme/payments".to_owned()),
        version: Some("v2.0.0".to_owned()),
    }
    .into_signal();

    SignalRepository::new(pool.clone(), organisation_a)
        .create(&signal)
        .await
        .unwrap();

    assert!(
        SignalRepository::new(pool, organisation_b)
            .get(signal.id)
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test(migrations = "./migrations")]
#[ignore = "requires DATABASE_URL and PostgreSQL"]
async fn signals_are_hidden_without_tenant_context(pool: PgPool) {
    let rows = sqlx::query("SELECT id FROM signals")
        .fetch_all(&pool)
        .await
        .unwrap();

    assert!(rows.is_empty());
}

async fn create_organisation(pool: &PgPool, id: Uuid) {
    sqlx::query("INSERT INTO organizations (id, name) VALUES ($1, $2)")
        .bind(id)
        .bind("Test organisation")
        .execute(pool)
        .await
        .unwrap();
}
