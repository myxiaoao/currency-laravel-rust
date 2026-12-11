use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Rates {
    /// How many weekdays may pass after the rates' date before `/health` reports them as stale.
    #[env("RATES_STALE_AFTER_DAYS", default = 3)]
    pub stale_after_days: usize,
}
