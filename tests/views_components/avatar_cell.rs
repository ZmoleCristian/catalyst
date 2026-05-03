use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::avatar_cell::*;

#[test]
    fn initials_two_words() {
        assert_eq!(initials_for("Jane Doe"), "JD");
    }

    #[test]
    fn initials_single_word() {
        assert_eq!(initials_for("alice"), "A");
    }

    #[test]
    fn initials_empty() {
        assert_eq!(initials_for(""), "?");
    }

    #[test]
    fn sizes_are_distinct() {
        assert_ne!(AvatarSize::Sm.as_str(), AvatarSize::Lg.as_str());
    }
