use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Http {
    /// The proxies whose `X-Forwarded-*` headers to trust: IP addresses, networks such as `10.0.0.0/8`, or `*`.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted_proxies: Vec<String>,

    /// How many requests a minute each client may send to `/api`.
    #[env("API_RATE_LIMIT", default = 60)]
    pub api_rate_limit: u32,
}
