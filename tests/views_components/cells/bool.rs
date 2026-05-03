use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::structs::vendored::leptos::BoolVariant;
use catalyst::views::components::vendored::cells::bool::*;

#[test]
    fn bool_variants_exist() {
        let _check = BoolVariant::Check;
        let _yesno = BoolVariant::YesNo;
        let _badge = BoolVariant::Badge;
    }
