//! Crisp Retina @2x RGBA monochrome template icon builder for macOS Menu Bar tray icons.

use tray_icon::Icon;

/// Simple anti-aliased SDF canvas for generating sharp macOS monochrome template icons.
pub struct IconCanvas {
    size: u32,
    rgba: Vec<u8>,
}

impl IconCanvas {
    pub fn new(size: u32) -> Self {
        Self {
            size,
            rgba: vec![0u8; (size * size * 4) as usize],
        }
    }

    /// Blends an alpha value `[0.0, 1.0]` at pixel `(x, y)` using monochrome black (for macOS template icons).
    pub fn blend_alpha(&mut self, x: u32, y: u32, alpha: f32) {
        if x >= self.size || y >= self.size || alpha <= 0.0 {
            return;
        }
        let idx = ((y * self.size + x) * 4) as usize;
        let existing = self.rgba[idx + 3] as f32 / 255.0;
        let combined = (existing + alpha * (1.0 - existing)).clamp(0.0, 1.0);
        self.rgba[idx] = 0;
        self.rgba[idx + 1] = 0;
        self.rgba[idx + 2] = 0;
        self.rgba[idx + 3] = (combined * 255.0).round() as u8;
    }

    /// Draws an anti-aliased rounded rectangle centered at `(cx, cy)` with half-extents `(hx, hy)` and corner radius `r`.
    pub fn fill_rounded_rect(&mut self, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) {
        for y in 0..self.size {
            for x in 0..self.size {
                let px = x as f32 + 0.5 - cx;
                let py = y as f32 + 0.5 - cy;
                let qx = px.abs() - hx + r;
                let qy = py.abs() - hy + r;
                let d = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_alpha(x, y, cov);
                }
            }
        }
    }

    /// Draws an anti-aliased hollow rounded rectangle stroke.
    pub fn stroke_rounded_rect(&mut self, cx: f32, cy: f32, hx: f32, hy: f32, r: f32, thickness: f32) {
        let half_t = thickness * 0.5;
        for y in 0..self.size {
            for x in 0..self.size {
                let px = x as f32 + 0.5 - cx;
                let py = y as f32 + 0.5 - cy;
                let qx = px.abs() - hx + r;
                let qy = py.abs() - hy + r;
                let d = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r;
                let dist = d.abs() - half_t;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_alpha(x, y, cov);
                }
            }
        }
    }

    /// Converts the canvas into a `tray_icon::Icon`.
    pub fn into_icon(self) -> Result<Icon, String> {
        Icon::from_rgba(self.rgba, self.size, self.size)
            .map_err(|e| format!("create tray icon: {e}"))
    }
}
