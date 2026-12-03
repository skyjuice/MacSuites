//! GitHub Release parsing, `SHA256SUMS.txt` verification lookup, and macOS asset selection.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CpuArch {
    Arm64,
    X86_64,
}

impl CpuArch {
    pub const fn current() -> Self {
        #[cfg(target_arch = "aarch64")]
        {
            Self::Arm64
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            Self::X86_64
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageKind {
    Dmg,
    Pkg,
    Zip,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub html_url: String,
    pub published_at: Option<String>,
    pub prerelease: bool,
    pub draft: bool,
    pub assets: Vec<ReleaseAsset>,
}

impl ReleaseInfo {
    /// Returns the URL of the `SHA256SUMS.txt` asset if published with this release.
    pub fn checksums_asset(&self) -> Option<&ReleaseAsset> {
        self.assets.iter().find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower == "sha256sums.txt"
                || lower == "sha256sums"
                || lower.ends_with(".sha256")
                || lower.contains("sha256sum")
        })
    }

    /// Clean version string without a leading `v`.
    pub fn clean_version(&self) -> &str {
        self.tag_name
            .trim()
            .strip_prefix('v')
            .or_else(|| self.tag_name.trim().strip_prefix('V'))
            .unwrap_or(self.tag_name.trim())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectedAsset {
    pub asset: ReleaseAsset,
    pub kind: PackageKind,
    pub expected_sha256: Option<String>,
}

/// Parses a `SHA256SUMS.txt` file into a map of `filename -> lowercase 64-hex sha256`.
pub fn parse_sha256sums(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.splitn(2, |c: char| c.is_ascii_whitespace());
        let Some(hash_raw) = parts.next() else {
            continue;
        };
        let Some(name_raw) = parts.next() else {
            continue;
        };
        let hash = hash_raw.trim().to_ascii_lowercase();
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let clean_name = name_raw
            .trim()
            .trim_start_matches('*')
            .trim_start_matches("./");
        if !clean_name.is_empty() {
            // Store both full relative name and basename for resilience.
            map.insert(clean_name.to_string(), hash.clone());
            if let Some(base) = clean_name.rsplit('/').next() {
                map.insert(base.to_string(), hash);
            }
        }
    }
    map
}

/// Chooses the best macOS release asset for the given CPU architecture, inspired by
/// ArtCraft Launcher's deterministic package priority.
///
/// Priority order for macOS:
/// 1. `<arch>-notarized.dmg`
/// 2. `<arch>.dmg`
/// 3. `universal.dmg`
/// 4. Generic `.dmg` (not tagged for the opposite architecture)
/// 5. `.pkg` (same arch preference)
/// 6. `.zip` (same arch preference)
pub fn select_macos_asset(
    release: &ReleaseInfo,
    arch: CpuArch,
    checksums: &HashMap<String, String>,
) -> Option<SelectedAsset> {
    let mut best: Option<(i32, PackageKind, &ReleaseAsset)> = None;

    for asset in &release.assets {
        let lower = asset.name.to_ascii_lowercase();
        let kind = if lower.ends_with(".dmg") {
            PackageKind::Dmg
        } else if lower.ends_with(".pkg") {
            PackageKind::Pkg
        } else if lower.ends_with(".zip") {
            PackageKind::Zip
        } else {
            continue;
        };

        let is_arm = lower.contains("arm64") || lower.contains("aarch64") || lower.contains("apple-silicon");
        let is_x86 = lower.contains("x86_64") || lower.contains("amd64") || lower.contains("intel");
        let is_universal = lower.contains("universal");
        let is_notarized = lower.contains("notarized");

        // Skip assets explicitly built for the wrong CPU architecture.
        match arch {
            CpuArch::Arm64 if is_x86 && !is_arm && !is_universal => continue,
            CpuArch::X86_64 if is_arm && !is_x86 && !is_universal => continue,
            _ => {}
        }

        let kind_score = match kind {
            PackageKind::Dmg => 300,
            PackageKind::Pkg => 200,
            PackageKind::Zip => 100,
        };
        let arch_score = match arch {
            CpuArch::Arm64 => {
                if is_arm {
                    60
                } else if is_universal {
                    40
                } else {
                    20
                }
            }
            CpuArch::X86_64 => {
                if is_x86 {
                    60
                } else if is_universal {
                    40
                } else {
                    20
                }
            }
        };
        let notarized_score = if is_notarized { 15 } else { 0 };
        let score = kind_score + arch_score + notarized_score;

        if best.is_none_or(|(best_score, _, _)| score > best_score) {
            best = Some((score, kind, asset));
        }
    }

    best.map(|(_, kind, asset)| SelectedAsset {
        expected_sha256: checksums.get(&asset.name).cloned(),
        asset: asset.clone(),
        kind,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_release() -> ReleaseInfo {
        ReleaseInfo {
            tag_name: "v0.1.0".into(),
            name: "v0.1.0".into(),
            body: "Initial release".into(),
            html_url: "https://github.com/skyjuice/MacMouse/releases/tag/v0.1.0".into(),
            published_at: Some("2026-11-29T00:00:00Z".into()),
            prerelease: false,
            draft: false,
            assets: vec![
                ReleaseAsset {
                    name: "MacMouse-v0.1.0-arm64-notarized.dmg".into(),
                    browser_download_url: "https://example.com/arm64-notarized.dmg".into(),
                    size: 5_000_000,
                },
                ReleaseAsset {
                    name: "MacMouse-v0.1.0-universal.dmg".into(),
                    browser_download_url: "https://example.com/universal.dmg".into(),
                    size: 8_000_000,
                },
                ReleaseAsset {
                    name: "MacMouse-v0.1.0-universal.pkg".into(),
                    browser_download_url: "https://example.com/universal.pkg".into(),
                    size: 8_100_000,
                },
                ReleaseAsset {
                    name: "SHA256SUMS.txt".into(),
                    browser_download_url: "https://example.com/SHA256SUMS.txt".into(),
                    size: 300,
                },
            ],
        }
    }

    #[test]
    fn parses_standard_sha256sums() {
        let hash = "a".repeat(64);
        let content = format!(
            "# checksums\n{hash}  MacMouse-v0.1.0-arm64-notarized.dmg\n{hash} *./MacMouse-v0.1.0-universal.dmg\n"
        );
        let parsed = parse_sha256sums(&content);
        assert_eq!(
            parsed.get("MacMouse-v0.1.0-arm64-notarized.dmg"),
            Some(&hash)
        );
        assert_eq!(parsed.get("MacMouse-v0.1.0-universal.dmg"), Some(&hash));
    }

    #[test]
    fn prefers_notarized_arm64_dmg_on_apple_silicon_and_universal_on_intel() {
        let rel = sample_release();
        let hash = "b".repeat(64);
        let mut sums = HashMap::new();
        sums.insert("MacMouse-v0.1.0-arm64-notarized.dmg".into(), hash.clone());

        let arm = select_macos_asset(&rel, CpuArch::Arm64, &sums).expect("arm asset");
        assert_eq!(arm.asset.name, "MacMouse-v0.1.0-arm64-notarized.dmg");
        assert_eq!(arm.kind, PackageKind::Dmg);
        assert_eq!(arm.expected_sha256, Some(hash));

        let intel = select_macos_asset(&rel, CpuArch::X86_64, &sums).expect("intel asset");
        assert_eq!(intel.asset.name, "MacMouse-v0.1.0-universal.dmg");
        assert_eq!(intel.kind, PackageKind::Dmg);
    }
}
