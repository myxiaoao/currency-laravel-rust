use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::str::FromStr;

use bigdecimal::{BigDecimal, RoundingMode};
use laravel::cache;
use laravel::errors::Status;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

const CACHE_KEY: &str = "exchange_rates:latest";

// Quote derived rates to six significant figures, as EC 1103/97 does for euro conversion rates...
const RATE_PRECISION: NonZeroU64 = NonZeroU64::new(6).unwrap();

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExchangeRates {
    pub date: Date,
    pub base: String,
    pub rates: BTreeMap<String, Decimal>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Conversion {
    pub from: String,
    pub to: String,
    pub amount: Decimal,
    pub result: Decimal,
    pub rate: Decimal,
    pub date: Date,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Rounding {
    /// Halves round away from zero, the commercial convention EC 1103/97 prescribes.
    #[default]
    HalfUp,
    /// Halves round to the nearest even digit, also known as banker's rounding.
    HalfEven,
}

impl FromStr for Rounding {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "half_up" => Ok(Self::HalfUp),
            "half_even" => Ok(Self::HalfEven),
            _ => Err("expected `half_up` or `half_even`".to_owned()),
        }
    }
}

impl From<Rounding> for RoundingMode {
    fn from(rounding: Rounding) -> Self {
        match rounding {
            Rounding::HalfUp => Self::HalfUp,
            Rounding::HalfEven => Self::HalfEven,
        }
    }
}

#[derive(Debug, thiserror::Error, Status)]
pub enum RateError {
    #[error("Currency code '{0}' not found in exchange rates")]
    #[status(404)]
    CurrencyNotFound(String),
}

impl ExchangeRates {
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

    pub fn currencies(&self) -> Vec<String> {
        let mut currencies: Vec<String> = self.rates.keys().chain([&self.base]).cloned().collect();
        currencies.sort();

        currencies
    }

    // The ECB publishes only on weekdays, so weekends never count against the rates...
    pub fn is_stale(&self, after_days: usize) -> bool {
        let today = laravel::time::today();

        let days_old = self
            .date
            .series(1.day())
            .skip(1)
            .take_while(|day| *day <= today)
            .filter(|day| day.is_weekday())
            .count();

        days_old > after_days
    }

    pub fn convert(&self, from: &str, to: &str, amount: Decimal, rounding: Rounding) -> Result<Conversion, RateError> {
        let from_rate = self.rate(from)?;
        let to_rate = self.rate(to)?;

        Ok(Conversion {
            from: from.to_owned(),
            to: to.to_owned(),
            result: round_money(&(&amount * &to_rate / &from_rate), to, rounding),
            amount,
            rate: round_rate(&(to_rate / from_rate), rounding),
            date: self.date,
        })
    }

    pub fn rebase(&self, base: &str, rounding: Rounding) -> Result<Self, RateError> {
        if base == self.base {
            return Ok(self.clone());
        }

        let base_rate = self.rate(base)?;

        let rates = self
            .rates
            .iter()
            .filter(|(currency, _)| *currency != base)
            .map(|(currency, rate)| (currency.clone(), round_rate(&(rate / &base_rate), rounding)))
            .chain([(
                self.base.clone(),
                round_rate(&(Decimal::from(1) / &base_rate), rounding),
            )])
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

fn round_rate(rate: &Decimal, rounding: Rounding) -> Decimal {
    from_big(&to_big(rate).with_precision_round(RATE_PRECISION, rounding.into())).normalized()
}

fn round_money(amount: &Decimal, currency: &str, rounding: Rounding) -> Decimal {
    from_big(&to_big(amount).with_scale_round(minor_units(currency), rounding.into()))
}

// ISO 4217 minor units; every other currency the ECB quotes uses two...
fn minor_units(currency: &str) -> i64 {
    match currency {
        "ISK" | "JPY" | "KRW" => 0,
        _ => 2,
    }
}

// Laravel's Decimal only rounds half-even by decimal places, so round through its exact text form...
fn to_big(value: &Decimal) -> BigDecimal {
    value
        .to_string()
        .parse()
        .expect("a Decimal prints as valid decimal text")
}

fn from_big(value: &BigDecimal) -> Decimal {
    value
        .to_plain_string()
        .parse()
        .expect("a BigDecimal prints as valid decimal text")
}
