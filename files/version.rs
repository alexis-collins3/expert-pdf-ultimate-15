//! Static build info for Expert Pdf Ultimate 15.

pub const BUILD_VERSION: &str  = "v2.1.24";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "85e718b58a17";
pub const BUILD_TIMESTAMP: u64 = 1745672665;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Expert Pdf Ultimate 15", BUILD_VERSION, BUILD_CHANNEL)
}
