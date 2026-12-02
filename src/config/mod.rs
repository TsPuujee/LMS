mod cors;
mod database;
pub mod library;

pub use library::Library;

use laravel::config::Section;

/// Proxies in front of the app, such as the TLS-terminating reverse proxy.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// Comma-separated IP addresses or networks, or `*` for any proxy.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
