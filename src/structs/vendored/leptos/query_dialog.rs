use leptos::prelude::Memo;

#[derive(Clone, Copy)]
pub struct QueryDialog {
    pub name: &'static str,
    pub visible: Memo<bool>,
    pub id: Memo<Option<i64>>,
}
