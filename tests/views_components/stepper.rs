use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::stepper::*;

#[test]
    fn step_status_strings() {
        assert_eq!(StepStatus::Pending.as_str(), "pending");
        assert_eq!(StepStatus::Active.as_str(), "active");
        assert_eq!(StepStatus::Done.as_str(), "done");
        assert_eq!(StepStatus::Error.as_str(), "error");
    }

    #[test]
    fn step_item_constructor() {
        let item = StepItem::new("Init", StepStatus::Active);
        assert_eq!(item.label, "Init");
        assert_eq!(item.status, StepStatus::Active);
    }
