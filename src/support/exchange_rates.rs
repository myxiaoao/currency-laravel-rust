use std::collections::BTreeMap;

use laravel::cache;
use laravel::errors::Status;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

const CACHE_KEY: &str = "exchange_rates:latest";

// Derived rates keep the precision the original rust_decimal service returned...
const SCALE: i64 = 28;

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
