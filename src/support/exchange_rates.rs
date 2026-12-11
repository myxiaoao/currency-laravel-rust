use std::collections::BTreeMap;

use laravel::cache;
use laravel::errors::Status;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

const CACHE_KEY: &str = "exchange_rates:latest";

/// Decimal places kept when a rate is derived by division...
const SCALE: i64 = 28;

/// One day's reference rates, quoted against a base currency.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExchangeRates {
    pub date: Date,
    pub base: String,
    pub rates: BTreeMap<String, Decimal>,
}

/// The outcome of converting an amount between two currencies.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Conversion {
    pub from: String,
    pub to: String,
    pub amount: Decimal,
    pub result: Decimal,
    pub rate: Decimal,
    pub date: Date,
}

#[derive(Debug, thiserror::Error, Status)]
pub enum RateError {
    #[error("Currency code '{0}' not found in exchange rates")]
    #[status(404)]
    CurrencyNotFound(String),
}

impl ExchangeRates {
    /// The stored rates, or a `503` when none have been fetched yet.
    pub async fn latest() -> laravel::Result<Self> {
        Self::cached()
            .await?
            .ok_or_else(|| laravel::abort_with(503, "No exchange rates available. Please try again later."))
    }

    pub async fn cached() -> laravel::Result<Option<Self>> {
        cache::get(CACHE_KEY).await
    }

    pub async fn remember(&self) -> laravel::Result<()> {
        // Outlive weekends and holidays when the ECB publishes nothing...
        cache::put(CACHE_KEY, self, 30.days()).await
    }

    /// Convert `amount` using the cross rate `to / from`, so any pair works without a full rebase.
    pub fn convert(&self, from: &str, to: &str, amount: Decimal) -> Result<Conversion, RateError> {
        let rate = if from == to {
            Decimal::from(1)
        } else {
            quotient(&self.rate(to)?, &self.rate(from)?)
        };

        Ok(Conversion {
            from: from.to_owned(),
            to: to.to_owned(),
            result: (&amount * &rate).normalized(),
            amount,
            rate,
            date: self.date,
        })
    }

    /// Quote every rate against `base` instead, listing the old base and leaving out the new one.
    pub fn rebase(&self, base: &str) -> Result<Self, RateError> {
        if base == self.base {
            return Ok(self.clone());
        }

        let base_rate = self.rate(base)?;

        let rates = self
            .rates
            .iter()
            .filter(|(currency, _)| *currency != base)
            .map(|(currency, rate)| (currency.clone(), quotient(rate, &base_rate)))
            .chain([(self.base.clone(), quotient(&Decimal::from(1), &base_rate))])
            .collect();

        Ok(Self {
            date: self.date,
            base: base.to_owned(),
            rates,
        })
    }

    fn rate(&self, currency: &str) -> Result<Decimal, RateError> {
        if currency == self.base {
            return Ok(Decimal::from(1));
        }

        self.rates
            .get(currency)
            .cloned()
            .ok_or_else(|| RateError::CurrencyNotFound(currency.to_owned()))
    }
}

fn quotient(dividend: &Decimal, divisor: &Decimal) -> Decimal {
    (dividend / divisor).round(SCALE).normalized()
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn converting_to_the_same_currency_keeps_the_amount() {
        let conversion = rates().convert("USD", "USD", decimal("100")).unwrap();

        assert_eq!(conversion.result, decimal("100"));
        assert_eq!(conversion.rate, decimal("1"));
    }

    #[test]
    fn converting_from_the_base_uses_the_published_rate() {
        let conversion = rates().convert("EUR", "USD", decimal("100")).unwrap();

        assert_eq!(conversion.rate, decimal("1.05"));
        assert_eq!(conversion.result, decimal("105"));
    }

    #[test]
    fn converting_to_the_base_inverts_the_rate() {
        let conversion = rates().convert("USD", "EUR", decimal("100")).unwrap();

        assert_eq!(conversion.rate, decimal("0.9523809523809523809523809524"));
        assert_eq!(conversion.result, decimal("95.23809523809523809523809524"));
    }

    #[test]
    fn converting_between_two_quoted_currencies_uses_the_cross_rate() {
        let conversion = rates().convert("USD", "JPY", decimal("100")).unwrap();

        assert_eq!(conversion.rate, quotient(&decimal("158.2"), &decimal("1.05")));
        assert_eq!(conversion.result, decimal("100") * conversion.rate.clone());
    }

    #[test]
    fn converting_an_unknown_currency_fails() {
        let error = rates().convert("USD", "XXX", decimal("100")).unwrap_err();

        assert!(matches!(error, RateError::CurrencyNotFound(currency) if currency == "XXX"));
    }

    #[test]
    fn a_round_trip_keeps_its_precision() {
        let rates = rates();
        let there = rates.convert("USD", "JPY", decimal("1000")).unwrap();
        let back = rates.convert("JPY", "USD", there.result).unwrap();

        assert!((back.result - decimal("1000")).abs() < decimal("0.0001"));
    }

    #[test]
    fn rebasing_on_the_current_base_changes_nothing() {
        assert_eq!(rates().rebase("EUR").unwrap(), rates());
    }

    #[test]
    fn rebasing_quotes_every_rate_against_the_new_base() {
        let rebased = rates().rebase("USD").unwrap();

        assert_eq!(rebased.base, "USD");
        assert_eq!(rebased.rates["EUR"], quotient(&decimal("1"), &decimal("1.05")));
        assert_eq!(rebased.rates["JPY"], quotient(&decimal("158.2"), &decimal("1.05")));
        assert!(!rebased.rates.contains_key("USD"));
    }

    #[test]
    fn rebasing_on_an_unknown_currency_fails() {
        assert!(matches!(rates().rebase("XXX"), Err(RateError::CurrencyNotFound(_))));
    }
}
