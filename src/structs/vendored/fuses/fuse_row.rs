use diesel::Queryable;

#[derive(Debug, Clone, Queryable)]
pub struct FuseRow {
    pub id: i64,
    pub name: String,
    pub flow_name: String,
    pub schedule_kind: String,
    pub schedule_spec: String,
    pub enabled: bool,
    pub last_run_at: Option<i64>,
    pub last_run_status: Option<String>,
    pub last_error: Option<String>,
    pub next_run_at: i64,
    pub run_count: i64,
    pub created_at: i64,
    pub updated_at: i64,
}
