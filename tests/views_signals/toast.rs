use leptos::prelude::*;
use catalyst::views::signals::vendored::toast::*;
use leptos::reactive::owner::Owner;

#[test]
    fn helpers_route_to_each_kind() {
        let owner = Owner::new();
        owner.with(|| {
            let store = ToastStore::new();
            store.success("ok");
            store.error("nope");
            store.info("fyi");
            store.warning("careful");
            let items = store.list().get_untracked();
            assert_eq!(items.len(), 4);
            assert_eq!(items[0].kind, ToastKind::Success);
            assert_eq!(items[1].kind, ToastKind::Error);
            assert_eq!(items[2].kind, ToastKind::Info);
            assert_eq!(items[3].kind, ToastKind::Warning);
            assert_eq!(items[0].message, "ok");
            assert_eq!(items[3].message, "careful");
        });
    }
