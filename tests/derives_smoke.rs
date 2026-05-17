#![recursion_limit = "4096"]

use catalyst::structs::vendored::derives::{EnumIter, EnumLabel, SortFields, SubEnum};
use serde::{Deserialize, Serialize};

#[derive(EnumLabel, EnumIter, SubEnum, Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[sub(Browsable, include(Open, Grace, PendingDraw, Drawing, Refunding, Refunded))]
#[sub(Active, include(Open, Grace, PendingDraw, Drawing))]
#[sub(Terminal, include(Refunded, Awarded, Cancelled))]
enum RaffleStatus {
    #[label("Hidden")]
    Hidden,
    #[label("Open")]
    Open,
    #[label("Grace")]
    Grace,
    #[label("Pending draw")]
    PendingDraw,
    #[label("Drawing")]
    Drawing,
    #[label("Refunding")]
    Refunding,
    #[label("Refunded")]
    Refunded,
    #[label("Awarded")]
    Awarded,
    #[label("Cancelled")]
    Cancelled,
}

#[derive(SortFields, Clone, Debug)]
#[allow(dead_code)]
struct RaffleAdminRow {
    id: i64,
    title: String,
    status: RaffleStatus,

    #[sort_exclude]
    manager_email: Option<String>,

    entries_count: i64,

    #[sort_as("created_at AT TIME ZONE 'UTC'")]
    #[label("Created (UTC)")]
    created_at: i64,
}

#[test]
fn enum_label_works() {
    assert_eq!(RaffleStatus::Open.label(), "Open");
    assert_eq!(RaffleStatus::PendingDraw.label(), "Pending draw");
}

#[test]
fn enum_iter_works() {
    assert_eq!(RaffleStatus::COUNT, 9);
    assert_eq!(RaffleStatus::ALL[0], RaffleStatus::Hidden);
    assert_eq!(RaffleStatus::ALL.last(), Some(&RaffleStatus::Cancelled));
}

#[test]
fn sub_enum_browsable_excludes_hidden() {
    assert_eq!(RaffleStatusBrowsable::COUNT, 6);
    assert!(RaffleStatusBrowsable::try_from(RaffleStatus::Hidden).is_err());
    assert_eq!(RaffleStatusBrowsable::try_from(RaffleStatus::Open).unwrap(), RaffleStatusBrowsable::Open);
}

#[test]
fn sub_enum_label_forwards_to_parent() {
    assert_eq!(RaffleStatusBrowsable::Open.label(), "Open");
    assert_eq!(RaffleStatusBrowsable::PendingDraw.label(), "Pending draw");
}

#[test]
fn sub_enum_into_parent_is_total() {
    let s: RaffleStatus = RaffleStatusBrowsable::Drawing.into();
    assert_eq!(s, RaffleStatus::Drawing);
}

#[test]
fn sub_enum_order_follows_include_list() {
    assert_eq!(RaffleStatusActive::ALL, &[
        RaffleStatusActive::Open,
        RaffleStatusActive::Grace,
        RaffleStatusActive::PendingDraw,
        RaffleStatusActive::Drawing,
    ]);
}

#[test]
fn sort_fields_emits_field_enum() {
    type F = <RaffleAdminRow as SortFields>::Field;
    assert_eq!(F::COUNT, 5);
    assert_eq!(F::Title.sql_name(), "title");
    assert_eq!(F::EntriesCount.sql_name(), "entries_count");
    assert_eq!(F::CreatedAt.sql_name(), "created_at AT TIME ZONE 'UTC'");
    assert_eq!(F::CreatedAt.label(), "Created (UTC)");
    assert_eq!(F::Title.label(), "Title");
}

#[test]
fn sort_fields_emits_assoc_consts() {
    let f: <RaffleAdminRow as SortFields>::Field = RaffleAdminRow::TITLE;
    assert_eq!(f.sql_name(), "title");
}

fn _assert_sub_enum_trait_bound<T: SubEnum<RaffleStatus>>() {}
fn _check_bounds() {
    _assert_sub_enum_trait_bound::<RaffleStatusBrowsable>();
    _assert_sub_enum_trait_bound::<RaffleStatusActive>();
    _assert_sub_enum_trait_bound::<RaffleStatusTerminal>();
}
