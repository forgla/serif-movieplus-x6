//! Static build info for Serif Movieplus X6.

pub const BUILD_VERSION: &str  = "v3.0.22";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "2e3cca8f8972";
pub const BUILD_TIMESTAMP: u64 = 1765775920;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Serif Movieplus X6", BUILD_VERSION, BUILD_CHANNEL)
}
