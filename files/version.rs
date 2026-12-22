//! Static build info for Waves Maserati Dmr.

pub const BUILD_VERSION: &str  = "v3.4.17";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "caea2fe2a609";
pub const BUILD_TIMESTAMP: u64 = 1718930282;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Maserati Dmr", BUILD_VERSION, BUILD_CHANNEL)
}
