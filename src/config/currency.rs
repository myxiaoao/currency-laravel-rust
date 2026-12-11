use laravel::config::Section;

use crate::support::Rounding;

#[derive(Debug, Clone, Section)]
pub struct Currency {
    /// How derived rates and converted amounts round: `half_up` (the default) or `half_even`.
    #[env("CURRENCY_ROUNDING")]
    pub rounding: Rounding,
}
