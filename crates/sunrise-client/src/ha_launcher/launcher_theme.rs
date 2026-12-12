//! Theme preview, presets and editable palettes share the settings scroll viewport.
use super::*;
use crate::ha_launcher::client::ui_theme::{
    BackgroundMode, GradientDirection, LauncherThemeConfig, THEME_ACCENT_SWATCHES,
    THEME_BG_SWATCHES_DARK, THEME_BG_SWATCHES_LIGHT, ThemeAppearance, ThemePreset,
};
use layout::ThemeGrid;
use settings_list::SettingsList;

impl SettingsList<'_> {
    pub(super) fn theme(
        &mut self,
        ui: &mut Ui,
        cfg: &LauncherThemeConfig,
        editing: Option<&str>,
        anim: &mut AnimState,
    ) {
        let [x, top, w, _] = self.area;
        let theme = cfg.resolve();
        let grid = ThemeGrid::new(w, ThemePreset::ALL.len(), theme.is_gradient);
        let active = editing
            .and_then(|id| grid.field_y(id))
            .map(|dy| [x, top + dy, w, 42.0]);
        let y = self.begin(ui, grid.height, active);

        // A live miniature of the selected home art, accent and surface.
        let reset = [x + w - 112.0, y + 17.0, 100.0, 42.0];
        self.list_targets.push((reset, Action::ResetTheme));
        if ui.clip_rect([x, y, w, 76.0]).is_some() {
            ui.rounded(x, y, w, 76.0, 15.0, theme.surface);
            let art_w = (w * 0.21).clamp(64.0, 156.0);
            let shrink = 2.0 * (1.0 - anim.theme.value);
            home::landscape(ui, [x + 10.0, y + 10.0, art_w, 56.0]);
            ui.rounded(
                x + 16.0 + shrink,
                y + 43.0 + shrink,
                26.0 - 2.0 * shrink,
                18.0 - 2.0 * shrink,
                6.0,
                theme.accent,
            );
            ui.icon(Icon::Play, x + 23.0, y + 46.0, 12.0, theme.on_accent);
            let left = x + art_w + 22.0;
            let room = reset[0] - left - 8.0;
            ui.text_clipped(
                Face::SemiBold,
                14.0,
                left,
                y + 15.0,
                room,
                theme.text_primary,
                tr(cfg.preset.label()),
            );
            ui.text_clipped(
                Face::Regular,
                12.0,
                left,
                y + 39.0,
                room,
                theme.text_muted,
                &cfg.custom_accent_hex,
            );
            button(
                ui,
                self.targets,
                reset,
                tr("Reset Default"),
                Action::ResetTheme,
                false,
            );
        }

        let group = if grid.stacked { w } else { (w - 10.0) * 0.5 };
        let groups = [
            (
                [x, y + 86.0, group, 42.0],
                [
                    (
                        tr("Dark"),
                        Action::SetThemeAppearance(ThemeAppearance::Dark),
                    ),
                    (
                        tr("Light"),
                        Action::SetThemeAppearance(ThemeAppearance::Light),
                    ),
                ],
                usize::from(theme.is_light),
            ),
            (
                if grid.stacked {
                    [x, y + 136.0, w, 42.0]
                } else {
                    [x + group + 10.0, y + 86.0, group, 42.0]
                },
                [
                    (
                        tr("Solid BG"),
                        Action::SetThemeBackgroundMode(BackgroundMode::Solid),
                    ),
                    (
                        tr("Gradient BG"),
                        Action::SetThemeBackgroundMode(BackgroundMode::Gradient),
                    ),
                ],
                usize::from(theme.is_gradient),
            ),
        ];
        for (track, (r, items, selected)) in groups.into_iter().enumerate() {
            for (i, (_, action)) in items.iter().enumerate() {
                self.list_targets
                    .push((ThemeGrid::cell(r, i, 2, 0.0), *action));
            }
            let position = anim.tab(track, selected);
            if ui.clip_rect(r).is_some() {
                segments(ui, self.targets, r, &items, selected, position);
            }
        }

        let heading = |ui: &mut Ui, offset: f32, text: &str| {
            ui.text_clipped(
                Face::SemiBold,
                12.5,
                x,
                y + offset - 24.0,
                w,
                my3_accent(),
                text,
            );
        };
        heading(ui, grid.presets, tr("PRESET THEMES"));
        for (i, preset) in ThemePreset::ALL.into_iter().enumerate() {
            let r = ThemeGrid::cell([x, y + grid.presets, w, 56.0], i, grid.columns, 8.0);
            let action = Action::SelectThemePreset(preset);
            self.list_targets.push((r, action));
            let Some(hit) = ui.clip_rect(r) else {
                continue;
            };
            self.targets.push((hit, action));
            let [rx, ry, rw, rh] = r;
            let selected = cfg.preset == preset;
            ui.rounded(
                rx,
                ry,
                rw,
                rh,
                12.0,
                if selected {
                    theme.surface_selected
                } else {
                    theme.surface
                },
            );
            if selected {
                ui.stroke_rounded(rx, ry, rw, rh, 12.0, 1.5, theme.accent);
            }
            let (bg, _, accent, ..) = preset.palette_rgb();
            let dot = color::hex(accent, 255);
            ui.rounded(rx + 10.0, ry + 10.0, 16.0, 16.0, 8.0, color::hex(bg, 255));
            ui.border(rx + 10.0, ry + 10.0, 16.0, 16.0, 8.0, dot);
            ui.rounded(rx + 20.0, ry + 15.0, 12.0, 12.0, 6.0, dot);
            ui.text_clipped(
                Face::SemiBold,
                12.0,
                rx + 38.0,
                ry + 9.0,
                rw - 44.0,
                theme.text_primary,
                tr(preset.label()),
            );
            ui.text_clipped(
                Face::Regular,
                10.5,
                rx + 10.0,
                ry + 31.0,
                rw - 20.0,
                theme.text_muted,
                tr(preset.subtitle()),
            );
        }

        heading(ui, grid.accent, tr("CUSTOM ACCENT COLOR"));
        heading(
            ui,
            grid.background,
            tr("CUSTOM SOLID BACKGROUND & SURFACE COLORS"),
        );
        let bg = if theme.is_light {
            &THEME_BG_SWATCHES_LIGHT
        } else {
            &THEME_BG_SWATCHES_DARK
        };
        for (offset, colors, value, accent) in [
            (
                grid.accent,
                &THEME_ACCENT_SWATCHES[..],
                &cfg.custom_accent_hex,
                true,
            ),
            (grid.background, &bg[..], &cfg.custom_bg_hex, false),
        ] {
            let field_w = if grid.stacked {
                w
            } else if accent {
                130.0
            } else {
                230.0
            };
            let swatch_w = if grid.stacked { w } else { w - field_w - 8.0 };
            for (i, &(rgb, hex, _)) in colors.iter().enumerate() {
                let r = ThemeGrid::cell([x, y + offset, swatch_w, 42.0], i, colors.len(), 0.0);
                let action = if accent {
                    Action::SelectAccentSwatch(rgb)
                } else {
                    Action::SelectBgSwatch(rgb)
                };
                self.list_targets.push((r, action));
                let Some(hit) = ui.clip_rect(r) else {
                    continue;
                };
                self.targets.push((hit, action));
                let d = (r[2] - 8.0).clamp(20.0, 30.0);
                let cx = r[0] + r[2] * 0.5;
                let cy = r[1] + r[3] * 0.5;
                ui.rounded(
                    cx - d * 0.5,
                    cy - d * 0.5,
                    d,
                    d,
                    d * 0.5,
                    color::hex(rgb, 255),
                );
                let selected = value.eq_ignore_ascii_case(hex);
                let radius = d * 0.5 + if selected { 2.5 } else { 0.0 };
                ui.stroke_rounded(
                    cx - radius,
                    cy - radius,
                    2.0 * radius,
                    2.0 * radius,
                    radius,
                    if selected { 2.0 } else { 1.0 },
                    if selected {
                        theme.text_primary
                    } else {
                        theme.border_strong
                    },
                );
            }
            let fields = [x + w - field_w, y + grid.hex_y(offset), field_w, 42.0];
            if accent {
                self.hex(ui, fields, tr("ACCENT HEX"), value, "theme_accent", editing);
            } else {
                self.hex(
                    ui,
                    ThemeGrid::cell(fields, 0, 2, 8.0),
                    tr("BG HEX"),
                    value,
                    "theme_bg",
                    editing,
                );
                self.hex(
                    ui,
                    ThemeGrid::cell(fields, 1, 2, 8.0),
                    tr("CARD HEX"),
                    &cfg.custom_surface_hex,
                    "theme_surface",
                    editing,
                );
            }
        }
        if theme.is_gradient {
            heading(
                ui,
                grid.directions,
                tr("CUSTOM GRADIENT DIRECTION & COLOR STOPS"),
            );
            for (i, dir) in GradientDirection::ALL.into_iter().enumerate() {
                let r = ThemeGrid::cell([x, y + grid.directions, w, 40.0], i, grid.columns, 8.0);
                self.choice(
                    ui,
                    r,
                    tr(dir.label()),
                    Action::SetGradientDirection(dir),
                    cfg.gradient_direction == dir,
                );
            }
            let fields = [x, y + grid.stops, w, 42.0];
            let count = if cfg.use_three_stops { 3 } else { 2 };
            self.hex(
                ui,
                ThemeGrid::cell(fields, 0, count, 8.0),
                tr("Stop 1"),
                &cfg.gradient_start_hex,
                "theme_grad_start",
                editing,
            );
            if cfg.use_three_stops {
                self.hex(
                    ui,
                    ThemeGrid::cell(fields, 1, count, 8.0),
                    tr("Mid Stop"),
                    &cfg.gradient_mid_hex,
                    "theme_grad_mid",
                    editing,
                );
            }
            self.hex(
                ui,
                ThemeGrid::cell(fields, count - 1, count, 8.0),
                tr("End Stop"),
                &cfg.gradient_end_hex,
                "theme_grad_end",
                editing,
            );

            let options = [x, y + grid.stops + 50.0, w, 42.0];
            if cfg.use_three_stops {
                self.choice(
                    ui,
                    ThemeGrid::cell(options, 0, 2, 8.0),
                    tr("Three colors"),
                    Action::ToggleGradientThreeStops,
                    true,
                );
                let pct = format!("{:.0}", cfg.gradient_mid_pos * 100.0);
                self.choice(
                    ui,
                    ThemeGrid::cell(options, 1, 2, 8.0),
                    &trf("Center {pct}%", &[("pct", &pct)]),
                    Action::StepGradientMidPos(1),
                    false,
                );
            } else {
                self.choice(
                    ui,
                    options,
                    tr("Add middle color"),
                    Action::ToggleGradientThreeStops,
                    false,
                );
            }
        }
        ui.set_clip(None);
    }

    fn choice(&mut self, ui: &mut Ui, r: [f32; 4], label: &str, action: Action, selected: bool) {
        self.list_targets.push((r, action));
        if ui.clip_rect(r).is_some() {
            button(ui, self.targets, r, label, action, selected);
        }
    }

    fn hex(
        &mut self,
        ui: &mut Ui,
        r: [f32; 4],
        label: &str,
        value: &str,
        id: &'static str,
        editing: Option<&str>,
    ) {
        let action = Action::Field(id);
        self.list_targets.push((r, action));
        if let Some(hit) = ui.clip_rect(r) {
            let [x, y, w, h] = r;
            ui.text_field(x, y, w, h, label, value, "#RRGGBB", editing == Some(id));
            self.targets.push((hit, action));
        }
    }
}
