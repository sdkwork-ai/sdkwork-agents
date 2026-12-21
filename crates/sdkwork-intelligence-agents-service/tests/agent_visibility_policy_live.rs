#![cfg(feature = "postgres-sync")]

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};

use sdkwork_intelligence_agents_service::{
    SQL_COUNT_AGENT, SQL_LIST_AGENT, SQL_SELECT_AGENT_VISIBILITY_POLICY,
    SQL_UPSERT_AGENT_VISIBILITY_POLICY,
};

const BASELINE: &str =
    include_str!("../../../database/ddl/baseline/postgres/0001_agents_baseline.sql");
const MIGRATION: &str =
    include_str!("../../../database/migrations/postgres/0014_agent_visibility_policy.up.sql");
const EXPERT_KIND_MIGRATION: &str =
    include_str!("../../../database/migrations/postgres/0015_expert_collection_kind.up.sql");
const POLICY_SCOPE_MIGRATION: &str = include_str!(
    "../../../database/migrations/postgres/0022_agent_visibility_policy_organization_scope.up.sql"
);

async fn connect(url: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect(url)
        .await
        .expect("connect Agents PostgreSQL test database")
}

async fn insert_agent(pool: &PgPool, id: i64, agent_id: &str, roles: &[&str]) {
    sqlx::query(
        "INSERT INTO ai_agent (
             id, uuid, tenant_id, organization_id, owner_user_id, agent_id, code,
             display_name, manifest_json, implementation_type, status, visibility,
             tags_json, allowed_role_codes, created_at, updated_at, version
         ) VALUES ($1, $2, 100001, 0, 100, $3, $4, $3,
                   '{\"category_code\":\"engineering\"}'::jsonb, 'sdkwork-native', 1, 1,
                   '[]'::jsonb, $5::jsonb, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 1)",
    )
    .bind(id)
    .bind(format!("agent-{id}"))
    .bind(agent_id)
    .bind(agent_id.replace('.', "-"))
    .bind(serde_json::json!(roles))
    .execute(pool)
    .await
    .expect("insert agent");
}

async fn list_agent_ids(
    pool: &PgPool,
    role_codes: &[&str],
    role_restriction_enabled: bool,
) -> Vec<String> {
    sqlx::query(SQL_LIST_AGENT)
        .bind(100001_i64)
        .bind(0_i64)
        .bind(None::<i64>)
        .bind(false)
        .bind(None::<String>)
        .bind(None::<i16>)
        .bind(10_i64)
        .bind(0_i64)
        .bind(None::<String>)
        .bind(Vec::<String>::new())
        .bind(None::<i16>)
        .bind(role_restriction_enabled)
        .bind(
            role_codes
                .iter()
                .map(|role| role.to_string())
                .collect::<Vec<_>>(),
        )
        .fetch_all(pool)
        .await
        .expect("list agents")
        .into_iter()
        .map(|row| {
            use sqlx::Row;
            row.try_get::<String, _>("agent_id").expect("agent_id")
        })
        .collect()
}

async fn count_agents(pool: &PgPool, role_codes: &[&str], role_restriction_enabled: bool) -> i64 {
    sqlx::query_scalar(SQL_COUNT_AGENT)
        .bind(100001_i64)
        .bind(0_i64)
        .bind(None::<i64>)
        .bind(false)
        .bind(None::<String>)
        .bind(None::<i16>)
        .bind(None::<String>)
        .bind(Vec::<String>::new())
        .bind(None::<i16>)
        .bind(role_restriction_enabled)
        .bind(
            role_codes
                .iter()
                .map(|role| role.to_string())
                .collect::<Vec<_>>(),
        )
        .fetch_one(pool)
        .await
        .expect("count agents")
}

/// Proves the Agent catalog query honors the tenant switch: off ignores role
/// grants, on hides an agent whose grants do not include the viewer's role.
#[tokio::test]
async fn catalog_role_switch_filters_the_agent_listing() {
    let url = match std::env::var("SDKWORK_AGENTS_POSTGRES_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => return,
    };
    let admin = connect(&url).await;
    let schema = format!(
        "agents_visibility_check_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA \"{schema}\"")))
        .execute(&admin)
        .await
        .expect("create Agents visibility schema");

    let pool = connect(&url).await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "SET search_path TO \"{schema}\""
    )))
    .execute(&pool)
    .await
    .expect("set Agents visibility search path");
    sqlx::raw_sql(BASELINE)
        .execute(&pool)
        .await
        .expect("apply Agents baseline");
    sqlx::raw_sql(MIGRATION)
        .execute(&pool)
        .await
        .expect("apply Agents visibility migration");
    sqlx::raw_sql(POLICY_SCOPE_MIGRATION)
        .execute(&pool)
        .await
        .expect("apply visibility policy organization scope migration");

    insert_agent(&pool, 1, "agent.engineering.open", &[]).await;
    insert_agent(&pool, 2, "agent.engineering.admin", &["org_admin"]).await;

    let open_only = list_agent_ids(&pool, &["org_finance"], false).await;
    assert_eq!(
        open_only.len(),
        2,
        "off: every viewer sees the same catalog"
    );
    assert_eq!(count_agents(&pool, &["org_finance"], false).await, 2);

    let restricted = list_agent_ids(&pool, &["org_finance"], true).await;
    assert_eq!(
        restricted,
        vec!["agent.engineering.open".to_string()],
        "on: a restricted agent is hidden from a role without a grant"
    );
    assert_eq!(count_agents(&pool, &["org_finance"], true).await, 1);

    let matched = list_agent_ids(&pool, &["org_admin"], true).await;
    assert_eq!(
        matched.len(),
        2,
        "on: a matching role sees the open and the granted agent"
    );

    let no_roles = list_agent_ids(&pool, &[], true).await;
    assert_eq!(
        no_roles,
        vec!["agent.engineering.open".to_string()],
        "on: an empty viewer role list reaches open rows only"
    );
    assert_eq!(
        count_agents(&pool, &[], true).await,
        1,
        "on: an empty viewer role count must agree with the page"
    );

    sqlx::query(
        "INSERT INTO agent_visibility_policy
             (tenant_id, organization_id, role_restriction_enabled, version, updated_by)
         VALUES (100001, 0, TRUE, 1, 42), (100001, 77, FALSE, 1, 43)",
    )
    .execute(&pool)
    .await
    .expect("write two organization-lane policies");
    for (organization_id, expected) in [(0_i64, true), (77_i64, false)] {
        let enabled: bool = sqlx::query_scalar(
            "SELECT role_restriction_enabled FROM agent_visibility_policy \
             WHERE tenant_id = 100001 AND organization_id = $1",
        )
        .bind(organization_id)
        .fetch_one(&pool)
        .await
        .expect("read the exact policy lane");
        assert_eq!(
            enabled, expected,
            "organization {organization_id} must read only its own policy"
        );
    }
    let updated = sqlx::query(SQL_UPSERT_AGENT_VISIBILITY_POLICY)
        .bind(100001_i64)
        .bind(77_i64)
        .bind(true)
        .bind(43_i64)
        .bind(1_i64)
        .fetch_one(&pool)
        .await
        .expect("upsert the organization policy row");
    assert_eq!(updated.try_get::<i64, _>("version").unwrap(), 2);
    let tenant_row = sqlx::query(SQL_SELECT_AGENT_VISIBILITY_POLICY)
        .bind(100001_i64)
        .bind(0_i64)
        .fetch_one(&pool)
        .await
        .expect("read the tenant-global policy row");
    assert_eq!(
        tenant_row
            .try_get::<bool, _>("role_restriction_enabled")
            .unwrap(),
        true
    );
    assert_eq!(tenant_row.try_get::<i64, _>("version").unwrap(), 1);
    let org_row = sqlx::query(SQL_SELECT_AGENT_VISIBILITY_POLICY)
        .bind(100001_i64)
        .bind(77_i64)
        .fetch_one(&pool)
        .await
        .expect("read the organization policy row");
    assert_eq!(
        org_row
            .try_get::<bool, _>("role_restriction_enabled")
            .unwrap(),
        true
    );
    assert_eq!(org_row.try_get::<i64, _>("version").unwrap(), 2);

    pool.close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP SCHEMA \"{schema}\" CASCADE"
    )))
    .execute(&admin)
    .await
    .expect("drop Agents visibility schema");
    admin.close().await;
}

#[tokio::test]
async fn expert_featured_migration_adds_kind_and_curation_columns() {
    let url = match std::env::var("SDKWORK_AGENTS_POSTGRES_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => return,
    };
    let admin = connect(&url).await;
    let schema = format!(
        "agents_featured_check_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA \"{schema}\"")))
        .execute(&admin)
        .await
        .expect("create Agents featured schema");
    let pool = connect(&url).await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "SET search_path TO \"{schema}\""
    )))
    .execute(&pool)
    .await
    .expect("set Agents featured search path");
    sqlx::raw_sql(BASELINE)
        .execute(&pool)
        .await
        .expect("apply Agents baseline");
    sqlx::raw_sql(EXPERT_KIND_MIGRATION)
        .execute(&pool)
        .await
        .expect("apply expert featured migration");

    let columns: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = 'ai_expert_collection' \
           AND column_name IN ('kind', 'artwork_url', 'visibility', 'allowed_role_codes_json')",
    )
    .fetch_one(&pool)
    .await
    .expect("count expert collection curation columns");
    assert_eq!(columns, 4);

    let kind_check: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.table_constraints \
         WHERE constraint_schema = current_schema() \
           AND table_name = 'ai_expert_collection' \
           AND constraint_name = 'ck_ai_expert_collection_kind'",
    )
    .fetch_one(&pool)
    .await
    .expect("count expert collection kind constraint");
    assert_eq!(kind_check, 1);

    pool.close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP SCHEMA \"{schema}\" CASCADE"
    )))
    .execute(&admin)
    .await
    .expect("drop Agents featured schema");
    admin.close().await;
}
