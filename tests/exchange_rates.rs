use std::collections::BTreeMap;

use laravel::numeric::Decimal;

use app::support::{ExchangeRates, RateError};

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn rates() -> ExchangeRates {
    ExchangeRates {
        date: "2024-12-04".parse().unwrap(),
        base: "EUR".to_owned(),
        rates: BTreeMap::from([
            ("USD".to_owned(), decimal("1.05")),
            ("GBP".to_owned(), decimal("0.85")),
            ("JPY".to_owned(), decimal("158.2")),
        ]),
    }
}

#[laravel::test]
fn converting_to_the_same_currency_keeps_the_amount() {
    let conversion = rates().convert("USD", "USD", decimal("100")).unwrap();

    assert_eq!(conversion.result, decimal("100"));
    assert_eq!(conversion.rate, decimal("1"));
}

#[laravel::test]
fn converting_from_the_base_uses_the_published_rate() {
    let conversion = rates().convert("EUR", "USD", decimal("100")).unwrap();

    assert_eq!(conversion.rate, decimal("1.05"));
    assert_eq!(conversion.result, decimal("105"));
}

#[laravel::test]
fn converting_to_the_base_inverts_the_rate() {
    let conversion = rates().convert("USD", "EUR", decimal("100")).unwrap();

    assert_eq!(conversion.rate, decimal("0.9523809523809523809523809524"));
    assert_eq!(conversion.result, decimal("95.23809523809523809523809524"));
}

#[laravel::test]
fn converting_between_two_quoted_currencies_uses_the_cross_rate() {
    let conversion = rates().convert("USD", "JPY", decimal("100")).unwrap();

    assert_eq!(conversion.rate, decimal("150.6666666666666666666666666667"));
    assert_eq!(conversion.result, decimal("15066.66666666666666666666666667"));
}

#[laravel::test]
fn converting_an_unknown_currency_fails() {
    let error = rates().convert("USD", "XXX", decimal("100")).unwrap_err();

    assert!(matches!(error, RateError::CurrencyNotFound(currency) if currency == "XXX"));
}

#[laravel::test]
fn a_round_trip_keeps_its_precision() {
    let rates = rates();
    let there = rates.convert("USD", "JPY", decimal("1000")).unwrap();
    let back = rates.convert("JPY", "USD", there.result).unwrap();

    assert!((back.result - decimal("1000")).abs() < decimal("0.0001"));
}

#[laravel::test]
fn rebasing_on_the_current_base_changes_nothing() {
    assert_eq!(rates().rebase("EUR").unwrap(), rates());
}

#[laravel::test]
fn rebasing_quotes_every_rate_against_the_new_base() {
    let rebased = rates().rebase("USD").unwrap();

    assert_eq!(rebased.base, "USD");
    assert_eq!(rebased.rates["EUR"], decimal("0.9523809523809523809523809524"));
    assert_eq!(rebased.rates["JPY"], decimal("150.6666666666666666666666666667"));
    assert!(!rebased.rates.contains_key("USD"));
}

#[laravel::test]
fn rebasing_on_an_unknown_currency_fails() {
    assert!(matches!(rates().rebase("XXX"), Err(RateError::CurrencyNotFound(_))));
}
