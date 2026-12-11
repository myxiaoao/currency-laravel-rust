mod update_rates;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // The ECB publishes its reference rates around 16:00 CET on working days...
    schedule.command("rates:update").daily_at("15:00").on_one_runner();
}
