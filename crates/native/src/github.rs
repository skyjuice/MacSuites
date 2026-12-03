//! GitHub Releases API client and `SHA256SUMS.txt` fetcher.

use macsuites_core::{
    parse_sha256sums, select_macos_asset, CpuArch, ReleaseAsset, ReleaseInfo, SelectedAsset,
    SuiteApp,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

const USER_AGENT: &str = concat!("MacSuites-Launcher/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone)]
pub struct FetchedReleases {
    pub latest: Option<ReleaseInfo>,
    pub selected_asset: Option<SelectedAsset>,
    pub checksums: HashMap<String, String>,
    pub history: Vec<ReleaseInfo>,
    pub error: Option<String>,
}

impl FetchedReleases {
    pub fn empty() -> Self {
        Self {
            latest: None,
            selected_asset: None,
            checksums: HashMap::new(),
            history: Vec::new(),
            error: None,
        }
    }
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

pub fn build_http_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("create http client: {e}"))
}

/// Fetches recent GitHub Releases and `SHA256SUMS.txt` for a `SuiteApp`.
pub fn fetch_app_releases(client: &reqwest::blocking::Client, app: &SuiteApp) -> FetchedReleases {
    let url = format!("https://api.github.com/repos/{}/releases?per_page=8", app.repo);
    let resp = match client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
    {
        Ok(r) => r,
        Err(e) => {
            return FetchedReleases {
                error: Some(format!("Network error: {e}")),
                ..FetchedReleases::empty()
            };
        }
    };

    let status = resp.status();
    if status.as_u16() == 404 {
        // Repo not yet published or no public releases — not an error state.
        return FetchedReleases::empty();
    }
    if status.as_u16() == 403 || status.as_u16() == 429 {
        return FetchedReleases {
            error: Some("GitHub API rate limit reached; try again shortly.".to_string()),
            ..FetchedReleases::empty()
        };
    }
    if !status.is_success() {
        return FetchedReleases {
            error: Some(format!("GitHub returned HTTP {}", status.as_u16())),
            ..FetchedReleases::empty()
        };
    }

    let raw: Vec<GhRelease> = match resp.json() {
        Ok(v) => v,
        Err(e) => {
            return FetchedReleases {
                error: Some(format!("Invalid GitHub release JSON: {e}")),
                ..FetchedReleases::empty()
            };
        }
    };

    let history: Vec<ReleaseInfo> = raw
        .into_iter()
        .filter(|r| !r.draft)
        .map(|r| ReleaseInfo {
            name: r
                .name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| r.tag_name.clone()),
            tag_name: r.tag_name,
            body: r.body.unwrap_or_default(),
            html_url: r.html_url,
            published_at: r.published_at,
            prerelease: r.prerelease,
            draft: r.draft,
            assets: r
                .assets
                .into_iter()
                .map(|a| ReleaseAsset {
                    name: a.name,
                    browser_download_url: a.browser_download_url,
                    size: a.size,
                })
                .collect(),
        })
        .collect();

    let latest = history
        .iter()
        .find(|r| !r.prerelease)
        .or_else(|| history.first())
        .cloned();

    let mut checksums = HashMap::new();
    let mut selected_asset = None;

    if let Some(ref rel) = latest {
        if let Some(sum_asset) = rel.checksums_asset() {
            if let Ok(sum_resp) = client.get(&sum_asset.browser_download_url).send() {
                if sum_resp.status().is_success() {
                    if let Ok(text) = sum_resp.text() {
                        checksums = parse_sha256sums(&text);
                    }
                }
            }
        }
        selected_asset = select_macos_asset(rel, CpuArch::current(), &checksums);
    }

    FetchedReleases {
        latest,
        selected_asset,
        checksums,
        history,
        error: None,
    }
}
