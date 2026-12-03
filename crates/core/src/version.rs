//! Lenient semantic version parsing & comparison for macOS bundles and GitHub release tags.

use semver::Version;

/// Parses version strings such as `"v0.2.3"`, `"0.1.0"`, `"1.2"`, or `"v0.4.0-beta.1"`.
pub fn parse_version(raw: &str) -> Option<Version> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);

    if let Ok(v) = Version::parse(stripped) {
        return Some(v);
    }

    // Handle 2-part versions like "1.2" -> "1.2.0"
    let (core, rest) = match stripped.find(['-', '+']) {
        Some(idx) => (&stripped[..idx], &stripped[idx..]),
        None => (stripped, ""),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() == 2 {
        let normalized = format!("{}.{}.0{}", parts[0], parts[1], rest);
        if let Ok(v) = Version::parse(&normalized) {
            return Some(v);
        }
    }
    None
}

/// Returns `true` when `candidate` is strictly newer than `installed`.
pub fn is_newer(installed: &str, candidate: &str) -> bool {
    match (parse_version(installed), parse_version(candidate)) {
        (Some(cur), Some(next)) => next > cur,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_prefixed_and_short_versions() {
        assert_eq!(parse_version("v0.2.3"), Some(Version::new(0, 2, 3)));
        assert_eq!(parse_version("0.1.0"), Some(Version::new(0, 1, 0)));
        assert_eq!(parse_version("1.4"), Some(Version::new(1, 4, 0)));
        assert!(parse_version("v0.2.0-beta.1").is_some());
        assert_eq!(parse_version("not-a-version"), None);
    }

    #[test]
    fn compares_versions_accurately() {
        assert!(is_newer("0.1.0", "v0.2.0"));
        assert!(is_newer("0.2.2", "v0.2.3"));
        assert!(!is_newer("0.2.3", "v0.2.3"));
        assert!(!is_newer("0.2.3", "v0.2.1"));
        assert!(is_newer("0.2.0-beta.1", "v0.2.0"));
    }
}
