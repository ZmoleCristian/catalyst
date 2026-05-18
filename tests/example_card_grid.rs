#![recursion_limit = "4096"]

use catalyst::{
    meltdown::MeltDown,
    structs::vendored::{
        derives::{EnumIter, EnumLabel, SortFields},
        list_query::{ListQuery, Page, Pagination, Sort, SortDir},
    },
    views::vendored::{
        builders::card_grid::CardGridBuilder,
        components::{Card, CardChip, CardCta, CardImage, CardProgress, CardSpecs, CardTitle},
    },
};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(EnumLabel, EnumIter, Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetStatus {
    #[label("Open")]
    Open,
    #[label("Grace")]
    Grace,
    #[label("Closed")]
    Closed,
}

#[derive(SortFields, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetCardPublic {
    pub id: i64,
    pub title: String,
    pub status: WidgetStatus,
    pub thumb_url: String,
    pub year: i32,
    pub price_pence: i64,
    pub progress_pct: i32,
    pub created_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WidgetFilters {
    pub status: Option<WidgetStatus>,
    pub search: String,
}

async fn fetch_widget_cards(q: ListQuery<WidgetFilters, Sort<WidgetCardPublic>>) -> Result<Page<WidgetCardPublic>, MeltDown> {
    let (page, size) = match q.pagination {
        Pagination::Offset { page, size } => (page, size),
        Pagination::Cursor { size, .. } => (1, size),
    };
    Ok(Page::offset(Vec::new(), 0, page, size))
}

pub fn widgets_page_view() -> AnyView {
    let filters: RwSignal<WidgetFilters> = RwSignal::new(WidgetFilters::default());
    let sort: RwSignal<Sort<WidgetCardPublic>> = RwSignal::new(Sort::new(WidgetCardPublic::CREATED_AT, SortDir::Desc));

    CardGridBuilder::<WidgetCardPublic, WidgetFilters, Sort<WidgetCardPublic>>::new(fetch_widget_cards)
        .filter_signal(filters.into())
        .sort_signal(sort.into())
        .page_size(24)
        .render(|row: &WidgetCardPublic| {
            let title = row.title.clone();
            let title_href = format!("/widgets/{}", row.id);
            let thumb = row.thumb_url.clone();
            let status = row.status;
            let year = row.year.to_string();
            let price = format!("{}p", row.price_pence);
            let pct = row.progress_pct;
            let cta_href = format!("/widgets/{}/enter", row.id);
            view! {
                <Card>
                    <CardImage src=thumb/>
                    <CardTitle text=title href=title_href/>
                    <CardChip<WidgetStatus> value=status/>
                    <CardSpecs items=vec![
                        (String::from("Year"), year),
                        (String::from("Price"), price),
                    ]/>
                    <CardProgress pct=pct/>
                    <CardCta href=cta_href>"Enter"</CardCta>
                </Card>
            }
            .into_any()
        })
        .build()
}

#[test]
fn fetcher_signature_is_pure_data_contract() {
    let _ = std::sync::Arc::new(fetch_widget_cards);
}

#[test]
fn enum_label_iter_emitted() {
    assert_eq!(WidgetStatus::COUNT, 3);
    assert_eq!(WidgetStatus::Open.label(), "Open");
}
