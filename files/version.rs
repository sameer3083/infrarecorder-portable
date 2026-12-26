//! Static build info for Infrarecorder Portable.

pub const BUILD_VERSION: &str  = "v3.0.20";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "ea8c32c4f1f6";
pub const BUILD_TIMESTAMP: u64 = 1796419431;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Infrarecorder Portable", BUILD_VERSION, BUILD_CHANNEL)
}
