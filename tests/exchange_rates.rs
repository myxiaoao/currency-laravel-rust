use std::collections::BTreeMap;

use laravel::numeric::Decimal;

use app::support::{ExchangeRates, RateError, Rounding};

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

fn convert(from: &str, to: &str, amount: &str) -> (String, String) {
    let conversion = rates().convert(from, to, decimal(amount), Rounding::HalfUp).unwrap();

    (conversion.rate.to_string(), conversion.result.to_string())
}

#[laravel::test]
fn converting_to_the_same_currency_keeps_the_amount() {
    assert_eq!(convert("USD", "USD", "100"), ("1".to_owned(), "100.00".to_owned()));
}

#[laravel::test]
fn converting_from_the_base_uses_the_published_rate() {
    assert_eq!(convert("EUR", "USD", "100"), ("1.05".to_owned(), "105.00".to_owned()));
}

#[laravel::test]
fn rates_keep_six_significant_figures() {
    assert_eq!(
        convert("USD", "EUR", "100"),
        ("0.952381".to_owned(), "95.24".to_owned())
    );
    assert_eq!(convert("USD", "GBP", "1"), ("0.809524".to_owned(), "0.81".to_owned()));
}

#[laravel::test]
fn amounts_round_to_the_target_currencys_minor_unit() {
    assert_eq!(convert("USD", "JPY", "100"), ("150.667".to_owned(), "15067".to_owned()));
}

#[laravel::test]
fn amounts_are_computed_from_the_unrounded_rate() {
    // 1,000,000 × 0.952381 would give 952381.00...
    assert_eq!(convert("USD", "EUR", "1000000").1, "952380.95");
}

#[laravel::test]
fn halves_round_up_by_default() {
    assert_eq!(convert("EUR", "USD", "0.10").1, "0.11");
}

#[laravel::test]
fn halves_may_round_to_even() {
    let conversion = rates()
        .convert("EUR", "USD", decimal("0.10"), Rounding::HalfEven)
        .unwrap();

    assert_eq!(conversion.result.to_string(), "0.10");
}

#[laravel::test]
fn rounding_modes_parse_from_their_names() {
    assert_eq!("half_up".parse(), Ok(Rounding::HalfUp));
    assert_eq!("half_even".parse(), Ok(Rounding::HalfEven));
    assert!("bankers".parse::<Rounding>().is_err());
    assert_eq!(Rounding::default(), Rounding::HalfUp);
}

#[laravel::test]
fn converting_an_unknown_currency_fails() {
    let error = rates()
        .convert("USD", "XXX", decimal("100"), Rounding::HalfUp)
        .unwrap_err();

    assert!(matches!(error, RateError::CurrencyNotFound(currency) if currency == "XXX"));
}

#[laravel::test]
fn a_round_trip_lands_on_the_same_amount() {
    let rates = rates();
    let there = rates.convert("USD", "JPY", decimal("1000"), Rounding::HalfUp).unwrap();
    let back = rates.convert("JPY", "USD", there.result, Rounding::HalfUp).unwrap();

    assert_eq!(back.result.to_string(), "1000.00");
}

#[laravel::test]
fn rebasing_on_the_current_base_changes_nothing() {
    assert_eq!(rates().rebase("EUR", Rounding::HalfUp).unwrap(), rates());
}

#[laravel::test]
fn rebasing_quotes_every_rate_against_the_new_base() {
    let rebased = rates().rebase("USD", Rounding::HalfUp).unwrap();

    assert_eq!(rebased.base, "USD");
    assert_eq!(rebased.rates["EUR"].to_string(), "0.952381");
    assert_eq!(rebased.rates["GBP"].to_string(), "0.809524");
    assert_eq!(rebased.rates["JPY"].to_string(), "150.667");
    assert!(!rebased.rates.contains_key("USD"));
}

#[laravel::test]
fn rebasing_on_an_unknown_currency_fails() {
    assert!(matches!(
        rates().rebase("XXX", Rounding::HalfUp),
        Err(RateError::CurrencyNotFound(_))
    ));
}
