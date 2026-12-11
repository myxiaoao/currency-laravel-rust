use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Ecb {
    /// The European Central Bank's daily reference rates feed.
    #[env("ECB_URL", default = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml")]
    pub url: String,
}
