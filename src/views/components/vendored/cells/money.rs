use leptos::prelude::*;
use stylance::import_crate_style;

pub use crate::structs::vendored::leptos::Currency;

import_crate_style!(style, "src/views/components/vendored/cells/money.module.scss");

pub fn format_money(amount: i64, currency: Currency) -> String {
    let decimals = currency.minor_unit_decimals() as i64;
    let divisor = 10_i64.pow(decimals as u32);
    let (sign, abs) = if amount < 0 { ("-", -amount) } else { ("", amount) };
    if decimals == 0 {
        format!("{}{}{}", sign, currency.symbol(), group_thousands(abs))
    } else {
        let major = abs / divisor;
        let minor = abs % divisor;
        format!(
            "{}{}{}.{:0>width$}",
            sign,
            currency.symbol(),
            group_thousands(major),
            minor,
            width = decimals as usize,
        )
    }
}

pub fn group_thousands(n: i64) -> String {
    let s = n.to_string();
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    chars
        .iter()
        .enumerate()
        .flat_map(|(i, c)| {
            let remaining = len - i;
            if i > 0 && remaining % 3 == 0 {
                Some(',').into_iter().chain(Some(*c))
            } else {
                None.into_iter().chain(Some(*c))
            }
        })
        .collect()
}

#[component]
pub fn MoneyCell(amount: i64, #[prop(default = Currency::Usd)] currency: Currency) -> impl IntoView {
    let display = format_money(amount, currency);
    view! {
        <span class=style::money>{display}</span>
    }
}

