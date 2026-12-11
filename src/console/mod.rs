mod update_rates;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // The ECB publishes around 16:00 CET, which moves in UTC with daylight saving, so poll hourly instead of guessing...
    schedule.command("rates:update").hourly().on_one_runner();
}
