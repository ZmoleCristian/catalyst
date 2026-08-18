mod common;

use catalyst::meltdown::MeltDown;
use common::{make_fixture, run_in_test, with_test_transaction, Fixture, TestCtx, TestCtxBuilder, TestPool, UserId};
use diesel::sql_query;
use diesel_async::{
    pooled_connection::{deadpool::Pool, AsyncDieselConnectionManager},
    AsyncPgConnection, RunQueryDsl,
};

#[derive(diesel::QueryableByName)]
struct CountRow {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    n: i64,
}

fn test_pool(url: &str) -> TestPool {
    let cfg = AsyncDieselConnectionManager::<AsyncPgConnection>::new(url);
    Pool::builder(cfg).max_size(2).build().expect("pool build")
}

fn env_url() -> Option<String> {
    std::env::var("DATABASE_URL_TEST").ok()
}

/// Trivial fixture: proves the `Fixture` trait + `make_fixture` entry point
/// round-trip through a live connection.
struct OneRow {
    n: i64,
}

impl Fixture for OneRow {
    async fn create(ctx: &mut TestCtx<'_>) -> Result<Self, MeltDown> {
        let rows: Vec<CountRow> = sql_query("SELECT 1::bigint AS n").load(&mut *ctx.conn).await.map_err(MeltDown::from)?;
        Ok(OneRow { n: rows[0].n })
    }
}

#[tokio::test]
async fn rollback_discards_changes_even_on_ok() {
    let Some(url) = env_url() else { return };
    let pool = test_pool(&url);

    let probe = format!("catalyst_rollback_probe_{}", uuid::Uuid::new_v4().simple());
    let probe_for_closure = probe.clone();

    let outcome = with_test_transaction(&pool, move |conn| {
        let probe = probe_for_closure;
        Box::pin(async move {
            let create_sql = format!("CREATE TABLE {} (i int)", probe);
            sql_query(create_sql).execute(conn).await.map_err(MeltDown::from)?;
            Ok::<(), MeltDown>(())
        })
    })
    .await;

    assert!(outcome.is_ok(), "wrapper returned Err: {:?}", outcome);

    let mut verify_conn = pool.get().await.expect("verify conn");
    let hits: Vec<CountRow> = diesel::sql_query("SELECT count(*)::bigint AS n FROM pg_class WHERE relname = $1 AND relkind = 'r'")
        .bind::<diesel::sql_types::Text, _>(&probe)
        .load(&mut *verify_conn)
        .await
        .expect("verify load");
    assert_eq!(hits[0].n, 0, "rollback did not discard CREATE TABLE");
}

#[tokio::test]
async fn run_in_test_binds_builder_session() {
    let Some(url) = env_url() else { return };
    let pool = test_pool(&url);

    let uid: UserId = 42;
    let observed = run_in_test(
        &pool,
        move |b| b.with_user(uid),
        |ctx| {
            let session = ctx.session_user_id;
            Box::pin(async move { Ok::<Option<UserId>, MeltDown>(session) })
        },
    )
    .await
    .expect("run_in_test");

    assert_eq!(observed, Some(uid), "builder session_user_id must reach the TestCtx");
}

#[tokio::test]
async fn builder_anonymous_wins_and_direct_apply_rebinds() {
    let Some(url) = env_url() else { return };
    let pool = test_pool(&url);

    with_test_transaction(&pool, |conn| {
        Box::pin(async move {
            let mut ctx = TestCtx::new(conn);

            TestCtx::builder().with_user(7).anonymous().apply(&mut ctx);
            assert_eq!(ctx.session_user_id, None, "anonymous() must clear the user");

            TestCtxBuilder::default().with_user(9).apply(&mut ctx);
            assert_eq!(ctx.session_user_id, Some(9), "apply() must rebind the user");

            Ok::<(), MeltDown>(())
        })
    })
    .await
    .expect("with_test_transaction");
}

#[tokio::test]
async fn fixture_roundtrip_through_make_fixture() {
    let Some(url) = env_url() else { return };
    let pool = test_pool(&url);

    with_test_transaction(&pool, |conn| {
        Box::pin(async move {
            let mut ctx = TestCtx::new(conn);
            let row: OneRow = make_fixture(&mut ctx).await?;
            assert_eq!(row.n, 1, "fixture must observe the live connection");
            Ok::<(), MeltDown>(())
        })
    })
    .await
    .expect("with_test_transaction");
}
