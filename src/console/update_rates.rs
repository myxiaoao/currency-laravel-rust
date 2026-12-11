use laravel::console::{Console, command};

use crate::services::ecb;

/// Fetch the latest exchange rates from the European Central Bank and store them.
#[command("rates:update")]
async fn update_rates(console: &mut Console) -> laravel::Result<()> {
    let rates = ecb::daily_rates().await?;

    rates.remember().await?;

    console.success(format!(
        "Stored {} exchange rates for {}.",
        rates.rates.len(),
        rates.date
    ));

    Ok(())
}
