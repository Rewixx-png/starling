//! Geometry shared by touch targets, controller focus and the animated indicator.
pub(super) struct Layout {
    pub(super) content_x: f32,
    pub(super) content_w: f32,
    pub(super) bottom: f32,
    pub(super) dock: bool,
    slot: [f32; 4],
    columns: usize,
    pages: usize,
}

impl Layout {
    pub(super) fn new(w: f32, h: f32, pages: usize) -> Self {
        // A narrow split-screen window has no room for a rail, even in landscape.
        let dock = w < 600.0 && (h >= 460.0 || w < 510.0);
        let short = h < 460.0;
        let edge = if dock { 12.0 } else { 18.0 };
        let rail = (w * 0.21).clamp(152.0, 192.0);
        let rows = if dock && !short && (w - 8.0) / (pages as f32) < 70.0 {
            2
        } else {
            1
        };
        let columns = pages.div_ceil(rows);
        let (content_x, bottom, slot) = if dock {
            let slot_h = if short { 44.0 } else { 52.0 };
            let bottom = h - rows as f32 * slot_h - 6.0;
            (
                edge,
                bottom,
                [4.0, bottom + 2.0, (w - 8.0) / columns as f32, slot_h],
            )
        } else {
            let step = ((h - 72.0) / pages as f32).min(56.0);
            (rail + edge, h, [10.0, 62.0, rail - 20.0, step])
        };
        Self {
            content_x,
            content_w: w - content_x - edge,
            bottom,
            dock,
            slot,
            columns,
            pages,
        }
    }

    pub(super) fn slot(&self, index: usize) -> [f32; 4] {
        let [x, y, w, h] = self.slot;
        if self.dock {
            let row = index / self.columns;
            let col = index % self.columns;
            let count = self.columns.min(self.pages - row * self.columns);
            let inset = (self.columns - count) as f32 * 0.5;
            [x + (inset + col as f32) * w, y + row as f32 * h, w, h]
        } else {
            [x, y + index as f32 * h, w, h]
        }
    }

    pub(super) fn indicator(&self, index: f32) -> [f32; 4] {
        let i = index.floor() as usize;
        let a = self.slot(i);
        let b = self.slot((i + 1).min(self.pages - 1));
        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * index.fract())
    }

    /// Keep launch and profile selection accessible even in a short window.
    pub(super) fn home(&self) -> [[f32; 4]; 3] {
        let x = self.content_x;
        let w = self.content_w;
        let stacked = (self.dock || w < 360.0) && self.bottom >= 410.0;
        let row_h = if stacked && self.bottom < 500.0 {
            48.0
        } else {
            60.0
        };
        let rows_h = if stacked { 2.0 * row_h + 8.0 } else { row_h };
        let available = self.bottom - 128.0 - rows_h;
        // On tall screens leave space for the profile shortcuts without
        // shrinking the cover below a normal landscape phone's height.
        let shortcuts = if available >= 390.0 { 138.0 } else { 0.0 };
        let art_h = (available - shortcuts).min(w * 0.88).max(64.0);
        let y = 64.0 + art_h + 12.0;
        let play_w = if stacked {
            w
        } else {
            (w * 0.42).clamp(132.0, 296.0)
        };
        let profile_w = if stacked { w } else { w - play_w - 12.0 };
        let play_y = if stacked { y + row_h + 8.0 } else { y };
        [
            [x, 64.0, w, art_h],
            [x, y, profile_w, row_h],
            [x + w - play_w, play_y, play_w, row_h],
        ]
    }

    /// Extra shortcuts fit only when Play and the status line leave enough room.
    pub(super) fn profile_content(&self, play: [f32; 4]) -> Option<[f32; 4]> {
        let start = play[1] + play[3];
        let available = self.bottom - 52.0 - start;
        if available < 126.0 {
            return None;
        }
        let top = start + ((available - 106.0) * 0.5).clamp(16.0, 40.0);
        Some([self.content_x, top, self.content_w, 106.0])
    }
}

/// Tall controls get their own line before they start crowding the setting name.
pub(super) struct SettingRow {
    pub(super) bounds: [f32; 4],
    pub(super) control: [f32; 4],
    pub(super) caption_w: f32,
    pub(super) two_lines: bool,
}

impl SettingRow {
    pub(super) fn new(x: f32, y: f32, w: f32, control_w: f32) -> Self {
        let stacked = w - control_w < 250.0 && control_w > 60.0;
        let caption_w = if stacked {
            w - 32.0
        } else {
            w - control_w - 40.0
        };
        let two_lines = control_w > 0.0 && caption_w < 410.0;
        let extra = if two_lines { 16.0 } else { 0.0 };
        let height = if stacked { 106.0 } else { 62.0 } + extra;
        let control = if stacked {
            [x + 14.0, y + 54.0 + extra, w - 28.0, 42.0]
        } else {
            [
                x + w - control_w - 14.0,
                y + 10.0 + extra * 0.5,
                control_w,
                42.0,
            ]
        };
        Self {
            bounds: [x, y, w, height],
            control,
            caption_w,
            two_lines,
        }
    }

    pub(super) fn adjuster(&self) -> [[f32; 4]; 3] {
        let [x, y, w, h] = self.control;
        let gap = 6.0;
        [
            [x, y, h, h],
            [x + h + gap, y, w - 2.0 * (h + gap), h],
            [x + w - h, y, h, h],
        ]
    }
}

/// Absolute offsets within the theme list, including controls below the fold.
/// The keyboard and controller use the same offsets as the color fields.
pub(super) struct ThemeGrid {
    pub(super) columns: usize,
    pub(super) stacked: bool,
    pub(super) presets: f32,
    pub(super) accent: f32,
    pub(super) background: f32,
    pub(super) directions: f32,
    pub(super) stops: f32,
    pub(super) height: f32,
}

impl ThemeGrid {
    pub(super) fn new(w: f32, presets: usize, gradient: bool) -> Self {
        let stacked = w < 500.0;
        let columns = if stacked { 2 } else { 4 };
        let presets_y = if stacked { 218.0 } else { 168.0 };
        let accent = presets_y + presets.div_ceil(columns) as f32 * 64.0 + 26.0;
        let row_height = if stacked { 128.0 } else { 80.0 };
        let background = accent + row_height;
        let directions = background + row_height;
        let stops = directions + if stacked { 96.0 } else { 48.0 };
        Self {
            columns,
            stacked,
            presets: presets_y,
            accent,
            background,
            directions,
            stops,
            height: if gradient {
                stops + 104.0
            } else {
                directions - 22.0
            },
        }
    }

    pub(super) fn hex_y(&self, palette: f32) -> f32 {
        palette + if self.stacked { 48.0 } else { 0.0 }
    }

    pub(super) fn field_y(&self, field: &str) -> Option<f32> {
        match field {
            "theme_accent" => Some(self.hex_y(self.accent)),
            "theme_bg" | "theme_surface" => Some(self.hex_y(self.background)),
            "theme_grad_start" | "theme_grad_mid" | "theme_grad_end" => Some(self.stops),
            _ => None,
        }
    }

    /// Divide a row into equal cells, optionally wrapping to another row.
    pub(super) fn cell([x, y, w, h]: [f32; 4], i: usize, cols: usize, gap: f32) -> [f32; 4] {
        let step = (w + gap) / cols as f32;
        [
            x + (i % cols) as f32 * step,
            y + (i / cols) as f32 * (h + gap),
            step - gap,
            h,
        ]
    }
}

/// Keep the model's gesture area between the two button columns.
pub(crate) struct Studio {
    pub(crate) tabs_y: f32,
    pub(crate) stage: [f32; 4],
    pub(crate) camera: [f32; 4],
    pub(crate) buttons: [[f32; 4]; 4],
    pub(crate) gallery: [f32; 3],
}

impl Studio {
    pub(crate) fn new([x, top, w, height]: [f32; 4]) -> Self {
        let h = top + height;
        let wide = w >= 500.0 || h < 476.0 || (w >= 410.0 && h < 520.0);
        let tabs_y = if h < 400.0 { top } else { top + 46.0 };
        let y = tabs_y + 48.0;
        let width = if wide { 248.0_f32.min(w * 0.41) } else { w };
        let stage_h = if wide {
            (h - y - 84.0).clamp(90.0, 276.0)
        } else {
            (h - y - 242.0).clamp(96.0, 192.0)
        };
        let edge = (width * 0.22).clamp(32.0, 40.0);
        let inset = edge + 9.0;
        let buttons = std::array::from_fn(|i| {
            let bx = if i < 2 {
                x + 5.0
            } else {
                x + width - edge - 5.0
            };
            let by = y + stage_h * 0.5 + if i % 2 == 0 { -edge - 3.0 } else { 3.0 };
            [bx, by, edge, edge]
        });
        Self {
            tabs_y,
            stage: [x, y, width, stage_h],
            camera: [x + inset, y, width - inset * 2.0, stage_h],
            buttons,
            gallery: if wide {
                [x + width + 16.0, y, w - width - 16.0]
            } else {
                [x, y + stage_h + 50.0, w]
            },
        }
    }
}

/// Keep the sun and cabin in view when the wide illustration is cropped for a tablet.
pub(super) fn crop((iw, ih): (u32, u32), w: f32, h: f32) -> [u32; 4] {
    let scale = (w / iw as f32).max(h / ih as f32);
    let width = ((w / scale).round() as u32).clamp(1, iw);
    let height = ((h / scale).round() as u32).clamp(1, ih);
    [
        ((iw - width) as f32 * 0.84).round() as u32,
        (ih - height) / 2,
        width,
        height,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_settings_keep_the_full_slider_below_the_label() {
        for w in [316.0, 386.0, 412.0, 540.0, 960.0] {
            let row = SettingRow::new(12.0, 60.0, w, 208.0);
            assert!(row.caption_w >= 200.0);
            let [minus, track, plus] = row.adjuster();
            assert!(minus[0] + minus[2] < track[0]);
            assert!(track[0] + track[2] < plus[0]);
            assert!(track[2] >= 112.0);
            assert!(plus[0] + plus[2] < 12.0 + w);
            assert!(plus[1] + plus[3] < 60.0 + row.bounds[3]);
            assert!(minus[1] >= 112.0 || minus[0] > 28.0 + row.caption_w);
        }
    }

    #[test]
    fn theme_list_exposes_every_hex_field_and_the_last_gradient_control() {
        for w in [316.0, 386.0, 499.0, 500.0, 960.0] {
            let solid = ThemeGrid::new(w, 8, false);
            let gradient = ThemeGrid::new(w, 8, true);
            let last = ThemeGrid::cell([0.0, solid.presets, w, 56.0], 7, solid.columns, 8.0);
            assert!(last[1] + last[3] < solid.accent - 22.0);
            assert!(solid.field_y("theme_surface").unwrap() + 42.0 <= solid.height);
            assert!(gradient.field_y("theme_grad_end").unwrap() + 48.0 + 42.0 <= gradient.height);
            if w < 500.0 {
                assert!(solid.field_y("theme_accent").unwrap() >= solid.accent + 42.0);
                assert!(solid.field_y("theme_bg").unwrap() >= solid.background + 42.0);
            }
        }
    }

    #[test]
    fn studio_keeps_the_camera_and_buttons_clear_of_the_gallery_and_status() {
        for (w, h) in [
            (316.0, 310.0),
            (316.0, 370.0),
            (316.0, 476.0),
            (386.0, 770.0),
            (670.0, 410.0),
        ] {
            for top in [62.0, 74.0] {
                let studio = Studio::new([12.0, top, w, h - top]);
                let [x, y, width, height] = studio.camera;
                assert!(width >= 44.0 && height >= 90.0);
                assert!(y + height + 42.0 <= h - 42.0);
                for [left, by, bw, bh] in studio.buttons {
                    assert!(left + bw <= x || left >= x + width);
                    assert!(by >= y && by + bh <= y + height);
                }
                let [gx, gy, gw] = studio.gallery;
                assert!(gx >= 12.0 + studio.stage[2] || gy >= y + height + 42.0);
                assert!(gw >= 140.0 && gy + 56.0 + 42.0 + 8.0 <= h - 42.0);
            }
        }
    }

    #[test]
    fn artwork_keeps_the_horizon_and_cabin_visible() {
        for (w, h) in [
            (320.0, 281.0),
            (320.0, 195.0),
            (600.0, 200.0),
            (960.0, 210.0),
        ] {
            let [x, y, width, height] = crop((384, 128), w, h);
            assert!(x <= 235 && x + width >= 343 && x + width <= 384);
            assert!(y <= 43 && y + height >= 78 && y + height <= 128);
        }
    }

    #[test]
    fn navigation_and_launch_targets_fit_the_available_viewport() {
        for (w, h) in [
            (340.0, 420.0),
            (500.0, 360.0),
            (340.0, 640.0),
            (410.0, 880.0),
            (500.0, 680.0),
            (600.0, 360.0),
            (760.0, 410.0),
            (880.0, 440.0),
            (1024.0, 768.0),
            (1366.0, 768.0),
        ] {
            let layout = Layout::new(w, h, 7);
            let mut rects: Vec<[f32; 4]> = Vec::new();
            assert_eq!(layout.indicator(6.0), layout.slot(6));
            let home = layout.home();
            let content = layout.profile_content(home[2]);
            if h >= 768.0 {
                assert!(content.is_some());
            } else if h <= 440.0 {
                assert!(content.is_none());
            }
            for rect in (0..7).map(|i| layout.slot(i)).chain(home).chain(content) {
                let [x, y, width, height] = rect;
                assert!(x >= 0.0 && y >= 56.0 && width >= 40.0 && height >= 40.0);
                assert!(x + width <= w && y + height <= h);
                for &[left, top, rw, rh] in &rects {
                    assert!(
                        left + rw <= x + 0.001
                            || top + rh <= y + 0.001
                            || x + width <= left + 0.001
                            || y + height <= top + 0.001
                    );
                }
                rects.push(rect);
            }
            let last = content.unwrap_or(home[2]);
            assert!(last[1] + last[3] <= layout.bottom - 48.0);
        }
    }
}
