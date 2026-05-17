#![recursion_limit = "4096"]

use std::sync::Arc;

use catalyst::meltdown::MeltDown;
use catalyst::structs::vendored::derives::{EnumLabel, SortFields};
use catalyst::structs::vendored::list_query::{
    ListQuery, Page, Pagination, Sort, SortDir,
};
use catalyst::structs::vendored::views::builders::CellAlign;
use catalyst::views::vendored::builders::table::{Col, TableBuilder};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(SortFields, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetAdminRow {
    pub id: i64,
    pub name: String,

    #[sort_exclude]
    pub owner_email: Option<String>,

    pub entries_count: i64,
    pub price_pence: i64,

    #[sort_as("created_at AT TIME ZONE 'UTC'")]
    #[label("Created (UTC)")]
    pub created_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WidgetAdminFilters {
    pub search: String,
    pub owner_id: i64,
}

async fn fetch_widget_admin_rows(
    q: ListQuery<WidgetAdminFilters, Sort<WidgetAdminRow>>,
) -> Result<Page<WidgetAdminRow>, MeltDown> {
    let _ = q.sort.field.sql_name();
    let _ = q.sort.dir.as_sql();
    let size = match q.pagination {
        Pagination::Offset { size, .. } => size,
        Pagination::Cursor { size, .. } => size,
    };
    let page = match q.pagination {
        Pagination::Offset { page, .. } => page,
        Pagination::Cursor { .. } => 1,
    };
    Ok(Page::offset(Vec::new(), 0, page, size))
}

pub fn admin_widgets_view() -> AnyView {
    let filters: RwSignal<WidgetAdminFilters> = RwSignal::new(WidgetAdminFilters::default());
    let sort: RwSignal<Sort<WidgetAdminRow>> =
        RwSignal::new(Sort::new(WidgetAdminRow::CREATED_AT, SortDir::Desc));

    TableBuilder::<WidgetAdminRow, WidgetAdminFilters>::new(fetch_widget_admin_rows)
        .filter_signal(filters.into())
        .sort_signal(sort.into())
        .page_size(50)
        .columns([
            Col::new("Name", |r: &WidgetAdminRow| {
                let name = r.name.clone();
                view! { <span>{name}</span> }.into_any()
            })
            .sortable(WidgetAdminRow::NAME),
            Col::new("Owner", |r: &WidgetAdminRow| {
                let label = match r.owner_email.clone() {
                    Some(email) => email,
                    None => String::from("\u{2014}"),
                };
                view! { <span>{label}</span> }.into_any()
            }),
            Col::new("Entries", |r: &WidgetAdminRow| {
                let n = r.entries_count;
                view! { <span>{n}</span> }.into_any()
            })
            .sortable(WidgetAdminRow::ENTRIES_COUNT)
            .align(CellAlign::End),
            Col::new("Price", |r: &WidgetAdminRow| {
                let n = r.price_pence;
                view! { <span>{n}</span> }.into_any()
            })
            .sortable(WidgetAdminRow::PRICE_PENCE)
            .align(CellAlign::End),
            Col::new("Created", |r: &WidgetAdminRow| {
                let ts = r.created_at;
                view! { <span>{ts}</span> }.into_any()
            })
            .sortable(WidgetAdminRow::CREATED_AT),
        ])
        .row_class(|r: &WidgetAdminRow| match r.entries_count {
            0 => String::from("muted"),
            _ => String::new(),
        })
        .build()
}

#[test]
fn typed_sort_field_handles_compile() {
    let s: Sort<WidgetAdminRow> = Sort::new(WidgetAdminRow::ENTRIES_COUNT, SortDir::Asc);
    assert_eq!(s.field.label(), "Entries Count");
    assert_eq!(s.field.sql_name(), "entries_count");
    assert_eq!(s.dir.as_sql(), "ASC");
}

#[test]
fn fetcher_signature_matches_builder_contract() {
    let _ = Arc::new(fetch_widget_admin_rows);
}
