use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::structs::vendored::leptos::BadgeColor;
use catalyst::views::components::vendored::cells::badge::*;

#[test]
    fn badge_colors_exist() {
        let _default = BadgeColor::Default;
        let _success = BadgeColor::Success;
        let _warning = BadgeColor::Warning;
        let _danger = BadgeColor::Danger;
        let _info = BadgeColor::Info;
    }
