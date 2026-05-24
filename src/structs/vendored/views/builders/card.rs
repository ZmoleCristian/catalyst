use leptos::prelude::AnyView;

pub struct CardBuilder {
    pub href: String,
    pub class: String,
    pub(crate) slots: Vec<CardSlot>,
}

pub(crate) enum CardSlot {
    Title(String),
    Image(String),
    Chip(AnyView),
    Body(AnyView),
    Footer(AnyView),
    Custom(AnyView),
}
