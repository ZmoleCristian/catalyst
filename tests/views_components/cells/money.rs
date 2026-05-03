use leptos::prelude::*;
use stylance::import_crate_style;
use catalyst::views::components::vendored::cells::money::*;

#[test]
    fn usd_format() {
        assert_eq!(format_money(100, Currency::Usd), "$1.00");
        assert_eq!(format_money(1_234_567, Currency::Usd), "$12,345.67");
    }

    #[test]
    fn eur_format() {
        assert_eq!(format_money(5000, Currency::Eur), "\u{20ac}50.00");
    }

    #[test]
    fn jpy_no_decimals() {
        assert_eq!(format_money(1500, Currency::Jpy), "\u{a5}1,500");
    }

    #[test]
    fn negative_amount() {
        assert_eq!(format_money(-999, Currency::Usd), "-$9.99");
    }

    #[test]
    fn zero() {
        assert_eq!(format_money(0, Currency::Usd), "$0.00");
    }
