use catalyst::{
    meltdown::MeltType,
    structs::vendored::config::pagination::PaginationConfig,
    structs::vendored::list_query::{ListQuery, ListResponse, Sort, SortDirection},
};
use std::sync::Once;

static CFG_ONCE: Once = Once::new();

fn ensure_cfg() {
    CFG_ONCE.call_once(|| unsafe {
        std::env::set_var("DATABASE_URL", "postgres://localhost/__unused__");
        std::env::set_var("DATABASE_MAX_POOL_SIZE", "4");
        std::env::set_var("SESSION_TTL_SECS", "604800");
        std::env::set_var("SESSION_COOKIE_NAME", "session");
        std::env::set_var("APP_DEMO_SETTING", "test");
        let cfg = catalyst::structs::vendored::config::app::AppConfig::load().expect("load cfg");
        let _ = catalyst::config::install(cfg);
    });
}

#[test]
fn defaults_when_query_empty() {
    ensure_cfg();
    let q = ListQuery::from_query_str("").expect("empty query is valid");
    assert_eq!(q.page, PaginationConfig::DEFAULTS.default_page);
    assert_eq!(q.page_size, PaginationConfig::DEFAULTS.default_page_size);
    assert!(q.sort.is_empty());
    assert!(q.filter.is_empty());
}

#[test]
fn parses_page_and_page_size() {
    ensure_cfg();
    let q = ListQuery::from_query_str("page=3&page_size=50").unwrap();
    assert_eq!(q.page, 3);
    assert_eq!(q.page_size, 50);
}

#[test]
fn page_size_clamps_to_max() {
    ensure_cfg();
    let max = PaginationConfig::DEFAULTS.max_page_size;
    let q = ListQuery::from_query_str(&format!("page_size={}", max + 999)).unwrap();
    assert_eq!(q.page_size, max);
}

#[test]
fn page_zero_is_bad_request() {
    ensure_cfg();
    let err = ListQuery::from_query_str("page=0").unwrap_err();
    assert!(err.is(MeltType::BadRequest));
}

#[test]
fn page_size_zero_is_bad_request() {
    ensure_cfg();
    let err = ListQuery::from_query_str("page_size=0").unwrap_err();
    assert!(err.is(MeltType::BadRequest));
}

#[test]
fn page_must_be_int() {
    ensure_cfg();
    let err = ListQuery::from_query_str("page=abc").unwrap_err();
    assert!(err.is(MeltType::BadRequest));
}

#[test]
fn parses_multi_sort_via_repeat_and_comma() {
    ensure_cfg();
    let q = ListQuery::from_query_str("sort=name&sort=-created_at,id").unwrap();
    assert_eq!(q.sort.len(), 3);
    assert_eq!(
        q.sort[0],
        Sort {
            column: "name".into(),
            direction: SortDirection::Asc
        }
    );
    assert_eq!(
        q.sort[1],
        Sort {
            column: "created_at".into(),
            direction: SortDirection::Desc
        }
    );
    assert_eq!(
        q.sort[2],
        Sort {
            column: "id".into(),
            direction: SortDirection::Asc
        }
    );
}

#[test]
fn sort_dash_only_is_rejected() {
    ensure_cfg();
    let err = ListQuery::from_query_str("sort=-").unwrap_err();
    assert!(err.is(MeltType::BadRequest));
}

#[test]
fn sort_invalid_column_is_rejected() {
    ensure_cfg();
    let err = ListQuery::from_query_str("sort=bad-col").unwrap_err();
    assert!(err.is(MeltType::BadRequest));
}

#[test]
fn parses_filters_with_url_encoding_and_keeps_order() {
    ensure_cfg();
    let q = ListQuery::from_query_str("filter%5Bname%5D=Jo%20hn&filter%5Brole%5D=admin&filter%5Bname%5D=Jane").unwrap();
    assert_eq!(q.filter.len(), 3);
    assert_eq!(q.filter[0], ("name".into(), "Jo hn".into()));
    assert_eq!(q.filter[1], ("role".into(), "admin".into()));
    assert_eq!(q.filter[2], ("name".into(), "Jane".into()));
    assert_eq!(q.filter_first("role"), Some("admin"));
    assert_eq!(q.filter_all("name").collect::<Vec<_>>(), vec!["Jo hn", "Jane"]);
}

#[test]
fn malformed_filter_bracket_is_rejected() {
    ensure_cfg();
    let err = ListQuery::from_query_str("filter%5Bfoo=x").unwrap_err();
    assert!(err.is(MeltType::BadRequest));
}

#[test]
fn empty_filter_column_is_rejected() {
    ensure_cfg();
    let err = ListQuery::from_query_str("filter%5B%5D=x").unwrap_err();
    assert!(err.is(MeltType::BadRequest));
}

#[test]
fn unknown_key_is_strict_rejected() {
    ensure_cfg();
    let err = ListQuery::from_query_str("page=1&fancy=true").unwrap_err();
    assert!(err.is(MeltType::BadRequest));
}

#[test]
fn sort_as_wire_round_trips() {
    ensure_cfg();
    let s = Sort {
        column: "created_at".into(),
        direction: SortDirection::Desc,
    };
    assert_eq!(s.as_wire(), "-created_at");
    let s = Sort {
        column: "name".into(),
        direction: SortDirection::Asc,
    };
    assert_eq!(s.as_wire(), "name");
}

#[test]
fn list_response_total_pages_ceil() {
    ensure_cfg();
    let r = ListResponse::new(Vec::<i32>::new(), 1, 25, 0);
    assert_eq!(r.total_pages, 0);
    let r = ListResponse::new(Vec::<i32>::new(), 1, 25, 1);
    assert_eq!(r.total_pages, 1);
    let r = ListResponse::new(Vec::<i32>::new(), 1, 25, 25);
    assert_eq!(r.total_pages, 1);
    let r = ListResponse::new(Vec::<i32>::new(), 1, 25, 26);
    assert_eq!(r.total_pages, 2);
    let r = ListResponse::new(Vec::<i32>::new(), 1, 10, 99);
    assert_eq!(r.total_pages, 10);
}

#[test]
fn list_response_from_query() {
    ensure_cfg();
    let q = ListQuery {
        page: 2,
        page_size: 50,
        ..Default::default()
    };
    let r = ListResponse::from_query(vec![1u32, 2, 3], &q, 120);
    assert_eq!(r.page, 2);
    assert_eq!(r.page_size, 50);
    assert_eq!(r.total, 120);
    assert_eq!(r.total_pages, 3);
    assert_eq!(r.items, vec![1u32, 2, 3]);
}

#[test]
fn list_response_serializes_to_expected_shape() {
    ensure_cfg();
    let r = ListResponse::new(vec!["a".to_string(), "b".to_string()], 1, 25, 2);
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(v["items"], serde_json::json!(["a", "b"]));
    assert_eq!(v["page"], 1);
    assert_eq!(v["page_size"], 25);
    assert_eq!(v["total"], 2);
    assert_eq!(v["total_pages"], 1);
}
