use crate::structs::vendored::leptos::RouteName;

#[derive(Clone)]
pub struct DocsNavEntry {
    pub route: RouteName,
    pub label: &'static str,
    pub exact: bool,
}

impl DocsNavEntry {
    pub fn new(route: RouteName, label: &'static str) -> Self {
        Self { route, label, exact: false }
    }

    pub fn exact(mut self) -> Self {
        self.exact = true;
        self
    }
}
