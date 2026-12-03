//! Unified Liquid Glass & Frosted Glass theme types and CSS tokens shared across MacSuites apps.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AppearanceMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SurfaceStyle {
    #[default]
    Liquid,
    Frosted,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GlassTheme {
    pub appearance: AppearanceMode,
    pub surface: SurfaceStyle,
    /// User-configurable translucency multiplier in `0.20..=0.95`.
    pub opacity: f32,
}

impl Default for GlassTheme {
    fn default() -> Self {
        Self {
            appearance: AppearanceMode::System,
            surface: SurfaceStyle::Liquid,
            opacity: 0.68,
        }
    }
}

impl GlassTheme {
    pub fn clamped_opacity(&self) -> f32 {
        self.opacity.clamp(0.20, 0.95)
    }
}

/// Shared base CSS custom properties for MacSuites Liquid Glass & Frosted Glass surfaces.
/// Apps can inject this `<style>` block so every tool in the suite shares the same typography,
/// hairline borders, glass elevation, and semantic status colors.
pub const SHARED_GLASS_CSS: &str = r#"
:root {
  color-scheme: light;
  --ms-font-sans: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", system-ui, sans-serif;
  --ms-font-mono: "SF Mono", ui-monospace, SFMono-Regular, Menlo, monospace;
  --ms-op: 0.68;

  --ms-ink: #151b26;
  --ms-ink-strong: #0b101b;
  --ms-muted: #525e73;
  --ms-muted-soft: #758298;
  --ms-accent: #245bd2;
  --ms-accent-bright: #3b82f6;
  --ms-accent-ink: #ffffff;
  --ms-selection: rgba(36, 91, 210, 0.12);
  --ms-selection-border: rgba(36, 91, 210, 0.30);

  --ms-canvas: linear-gradient(180deg, rgba(248,250,255,calc(0.26 + var(--ms-op)*0.68)) 0%, rgba(242,245,251,calc(0.32 + var(--ms-op)*0.64)) 100%);
  --ms-header-bg: rgba(248, 250, 255, calc(0.28 + var(--ms-op)*0.56));
  --ms-card-bg: linear-gradient(168deg, rgba(255,255,255,calc(0.50 + var(--ms-op)*0.48)) 0%, rgba(249,251,255,calc(0.42 + var(--ms-op)*0.52)) 100%);
  --ms-card-hover: linear-gradient(168deg, rgba(255,255,255,calc(0.64 + var(--ms-op)*0.34)) 0%, rgba(246,249,255,calc(0.56 + var(--ms-op)*0.40)) 100%);
  --ms-card-border: rgba(15, 23, 42, 0.10);
  --ms-card-highlight: inset 0 1px 0 rgba(255, 255, 255, 0.92);
  --ms-card-shadow: 0 1px 2px rgba(15, 23, 42, 0.04), 0 8px 24px rgba(15, 23, 42, 0.05);
  --ms-panel-bg: rgba(250, 252, 255, 0.92);
  --ms-line: rgba(15, 23, 42, 0.085);
  --ms-control-bg: rgba(255, 255, 255, calc(0.58 + var(--ms-op)*0.36));
  --ms-control-hover: rgba(238, 243, 253, 0.96);
  --ms-control-border: rgba(15, 23, 42, 0.14);
  --ms-seg-bg: rgba(15, 23, 42, 0.065);
  --ms-seg-active: rgba(255, 255, 255, 0.96);

  --ms-ok: #10b981;
  --ms-ok-bg: rgba(16, 185, 129, 0.13);
  --ms-ok-border: rgba(16, 185, 129, 0.30);
  --ms-ok-ink: #047857;
  --ms-warn: #d97706;
  --ms-warn-bg: rgba(245, 158, 11, 0.15);
  --ms-warn-border: rgba(217, 119, 6, 0.34);
  --ms-warn-ink: #92400e;
  --ms-danger: #dc2626;
  --ms-danger-bg: rgba(239, 68, 68, 0.12);
  --ms-danger-border: rgba(220, 38, 38, 0.32);
  --ms-danger-ink: #991b1b;

  --ms-radius: 14px;
  --ms-ease: cubic-bezier(0.22, 1, 0.36, 1);
}

html[data-surface="frosted"][data-tone="light"] {
  --ms-canvas: rgba(245, 247, 251, calc(0.36 + var(--ms-op)*0.60));
  --ms-card-bg: rgba(255, 255, 255, calc(0.56 + var(--ms-op)*0.42));
  --ms-card-highlight: none;
}

html[data-tone="dark"] {
  color-scheme: dark;
  --ms-ink: #edf2fb;
  --ms-ink-strong: #ffffff;
  --ms-muted: #a6b4cc;
  --ms-muted-soft: #7e8ea8;
  --ms-accent: #5b93ff;
  --ms-accent-bright: #7eb0ff;
  --ms-accent-ink: #081224;
  --ms-selection: rgba(91, 147, 255, 0.18);
  --ms-selection-border: rgba(126, 176, 255, 0.36);

  --ms-canvas: linear-gradient(180deg, rgba(16,20,30,calc(0.36 + var(--ms-op)*0.58)) 0%, rgba(11,14,22,calc(0.44 + var(--ms-op)*0.52)) 100%);
  --ms-header-bg: rgba(18, 23, 35, calc(0.38 + var(--ms-op)*0.52));
  --ms-card-bg: linear-gradient(168deg, rgba(30,37,54,calc(0.46 + var(--ms-op)*0.46)) 0%, rgba(22,27,40,calc(0.42 + var(--ms-op)*0.50)) 100%);
  --ms-card-hover: linear-gradient(168deg, rgba(38,47,68,calc(0.56 + var(--ms-op)*0.38)) 0%, rgba(28,35,51,calc(0.52 + var(--ms-op)*0.42)) 100%);
  --ms-card-border: rgba(255, 255, 255, 0.10);
  --ms-card-highlight: inset 0 1px 0 rgba(255, 255, 255, 0.12);
  --ms-card-shadow: 0 2px 6px rgba(0, 0, 0, 0.28), 0 10px 28px rgba(0, 0, 0, 0.24);
  --ms-panel-bg: rgba(20, 25, 38, 0.94);
  --ms-line: rgba(255, 255, 255, 0.085);
  --ms-control-bg: rgba(255, 255, 255, 0.075);
  --ms-control-hover: rgba(255, 255, 255, 0.13);
  --ms-control-border: rgba(255, 255, 255, 0.13);
  --ms-seg-bg: rgba(255, 255, 255, 0.065);
  --ms-seg-active: rgba(255, 255, 255, 0.16);

  --ms-ok: #34d399;
  --ms-ok-bg: rgba(52, 211, 153, 0.15);
  --ms-ok-border: rgba(52, 211, 153, 0.34);
  --ms-ok-ink: #6ee7b7;
  --ms-warn: #fbbf24;
  --ms-warn-bg: rgba(251, 191, 36, 0.15);
  --ms-warn-border: rgba(251, 191, 36, 0.34);
  --ms-warn-ink: #fde68a;
  --ms-danger: #f87171;
  --ms-danger-bg: rgba(248, 113, 113, 0.15);
  --ms-danger-border: rgba(248, 113, 113, 0.34);
  --ms-danger-ink: #fca5a5;
}

html[data-surface="frosted"][data-tone="dark"] {
  --ms-canvas: rgba(15, 19, 28, calc(0.46 + var(--ms-op)*0.50));
  --ms-card-bg: rgba(26, 32, 46, calc(0.52 + var(--ms-op)*0.44));
  --ms-card-highlight: none;
}
"#;
