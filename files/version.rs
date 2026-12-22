//! Static build info for Ik Multimedia Hammond B 3X.

pub const BUILD_VERSION: &str  = "v4.6.6";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "f35642ef5be2";
pub const BUILD_TIMESTAMP: u64 = 1715681673;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ik Multimedia Hammond B 3X", BUILD_VERSION, BUILD_CHANNEL)
}
