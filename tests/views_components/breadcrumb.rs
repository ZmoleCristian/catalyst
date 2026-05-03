use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_crate_style;
use catalyst::views::components::vendored::breadcrumb::*;
use catalyst::structs::vendored::leptos::RouteName;

#[test]
    fn breadcrumb_linked_item() {
        let item = BreadcrumbItem::linked("Home", RouteName::Dashboard);
        assert_eq!(item.label, "Home");
        assert!(item.to.is_some());
    }

    #[test]
    fn breadcrumb_current_item() {
        let item = BreadcrumbItem::current("Detail");
        assert!(item.to.is_none());
    }
