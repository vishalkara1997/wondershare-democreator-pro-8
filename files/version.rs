//! Static build info for Wondershare Democreator Pro 8.

pub const BUILD_VERSION: &str  = "v3.7.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "be07f88481e5";
pub const BUILD_TIMESTAMP: u64 = 1794951091;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Wondershare Democreator Pro 8", BUILD_VERSION, BUILD_CHANNEL)
}
