//! A row has one geometry for drawing, hit testing, IME placement and controller focus.
use super::*;
use crate::ha_launcher::client::touch::ControlStyle;
use layout::SettingRow;

use crate::ha_launcher::client::{settings, touch};

/// Retain the selected profile's settings while scrolling or animating.
/// An edit or profile change invalidates this snapshot.
pub(in super::super) struct SettingsData {
    pub(super) game: settings::Settings,
    pub(super) touch: touch::Settings,
    pub(super) presets: usize,
}

impl SettingsData {
    pub(super) fn load(home: &std::path::Path, controls: bool) -> Box<Self> {
        let touch = touch::Settings::load_from(&home.join("sunrise-touch.json"));
        let presets = if controls {
            touch::Settings::list_presets(home, touch.control_style).len()
        } else {
            0
        };
        Box::new(Self {
            game: settings::Settings::load(&home.join("options.txt")),
            touch,
            presets,
        })
    }
}

/// A drag previews in memory. Only release uses the launcher's persistent edit path.
pub(super) trait EditSettings {
    fn modify_game_settings(&mut self, f: impl FnOnce(&mut settings::Settings));
    fn modify_touch_settings(&mut self, f: impl FnOnce(&mut touch::Settings));

    fn apply_slider_fraction(&mut self, action: Action, frac: f32) {
        let t = frac.clamp(0.0, 1.0);
        match action {
            Action::RenderScaleDelta(_) => {
                self.modify_game_settings(|s| {
                    s.sunrise.resolution_scale = 25 + (t * 35.0).round() as u32 * 5
                });
            }
            Action::DisplayMarginDelta(option, _) => {
                self.modify_game_settings(|s| {
                    option.set(s, (t * option.max() as f32).round() as i32)
                });
            }
            Action::RenderDistDelta(_) => {
                let rd = (2.0 + t * 30.0).round() as i32;
                self.modify_game_settings(|s| s.render_distance = rd.clamp(2, 32));
            }
            Action::SimDistDelta(_) => {
                let sd = (5.0 + t * 27.0).round() as i32;
                self.modify_game_settings(|s| s.simulation_distance = sd.clamp(5, 32));
            }
            Action::FovDelta(_) => {
                let fov = (30.0 + t * 80.0).round();
                self.modify_game_settings(|s| s.fov = fov.clamp(30.0, 110.0));
            }
            Action::TouchSensDelta(_) => {
                let v = ((0.10 + t * 2.90) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| ts.sensitivity = v.clamp(0.10, 3.0));
            }
            Action::MouseSensDelta(_) => {
                let v = ((0.05 + t * 0.95) * 100.0).round() / 100.0;
                self.modify_game_settings(|s| s.sensitivity = f64::from(v.clamp(0.05, 1.0)));
            }
            Action::ButtonScaleDelta(_) => {
                let v = ((0.50 + t * 1.50) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| ts.button_scale = v.clamp(0.50, 2.00));
            }
            Action::PointerSizeDelta(_) => {
                let v = ((0.50 + t * 1.50) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| {
                    ts.virtual_mouse_pointer_scale = v.clamp(0.50, 2.0)
                });
            }
            Action::GyroSensDelta(_) => {
                let v = ((0.10 + t * 2.90) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| ts.gyro_sensitivity = v.clamp(0.10, 3.0));
            }
            _ => {}
        }
    }
}

impl EditSettings for SettingsData {
    fn modify_game_settings(&mut self, f: impl FnOnce(&mut settings::Settings)) {
        f(&mut self.game);
    }

    fn modify_touch_settings(&mut self, f: impl FnOnce(&mut touch::Settings)) {
        f(&mut self.touch);
    }
}

impl EditSettings for Launcher {
    fn modify_game_settings(
        &mut self,
        f: impl FnOnce(&mut crate::ha_launcher::client::settings::Settings),
    ) {
        self.catalog.config.update_game_settings(&self.home, f);
    }

    fn modify_touch_settings(
        &mut self,
        f: impl FnOnce(&mut crate::ha_launcher::client::touch::Settings),
    ) {
        let game_home = self.catalog.config.game_home(&self.home);
        let _ = std::fs::create_dir_all(&game_home);
        let mut t = crate::ha_launcher::client::touch::Settings::load_from(
            &game_home.join("sunrise-touch.json"),
        );
        f(&mut t);
        if !t.is_default_preset() {
            let _ = t.save_replace_preset(&game_home);
        } else {
            let _ = t.save_to(&game_home.join("sunrise-touch.json"));
        }
    }
}

pub(super) struct SettingsList<'a> {
    pub(super) area: [f32; 4],
    pub(super) sliders: &'a mut Vec<SliderTrack>,
    pub(super) targets: &'a mut Vec<([f32; 4], Action)>,
    pub(super) list_targets: &'a mut Vec<([f32; 4], Action)>,
    pub(super) scroll: &'a mut f32,
    pub(super) view: &'a mut Option<[f32; 3]>,
    pub(super) feedback: Option<(Action, Instant)>,
}

impl SettingControl<'_> {
    fn layout(&self, x: f32, y: f32, w: f32) -> SettingRow {
        let control_w = match self {
            Self::SectionHeader(..) => 0.0,
            Self::Toggle(..) => 52.0,
            Self::Button(..) => 176.0,
            Self::TextField { .. } => 186.0,
            Self::Slider { .. } => 208.0,
        };
        SettingRow::new(x, y, w, control_w)
    }
}

impl SettingsList<'_> {
    pub(super) fn begin(&mut self, ui: &mut Ui, content_h: f32, active: Option<[f32; 4]>) -> f32 {
        let [_, top, _, height] = self.area;
        let max = (content_h - height).max(0.0);
        let view = [top, top + height, max];
        *self.view = Some(view);
        *self.scroll = self.scroll.clamp(0.0, max);
        if let Some(mut rect) = active {
            rect[1] -= *self.scroll;
            *self.scroll = super::super::gesture::reveal(*self.scroll, rect, view);
        }
        ui.set_clip(Some(self.area));
        top - *self.scroll
    }

    pub(super) fn draw(
        &mut self,
        ui: &mut Ui,
        rows: &[(&str, &str, SettingControl<'_>)],
        picker: Option<ControlStyle>,
    ) {
        let [x, top, w, _] = self.area;
        let mut offset = if picker.is_some() { 74.0 } else { 0.0 };
        let mut active = None;
        for (_, _, control) in rows {
            let row = control.layout(x, top + offset, w);
            if matches!(control, SettingControl::TextField { active: true, .. }) {
                active = Some(row.control);
            }
            offset += row.bounds[3] + 8.0;
        }
        let mut y = self.begin(ui, offset, active);
        if let Some(style) = picker {
            self.picker(ui, x, y, w, style);
            y += 74.0;
        }
        for &(title, subtitle, control) in rows {
            let row = control.layout(x, y, w);
            self.register(&row, control);
            if ui.clip_rect(row.bounds).is_some() {
                self.card(ui, &row, title, subtitle, control);
            }
            y += row.bounds[3] + 8.0;
        }
        ui.set_clip(None);
    }

    /// Keep a full controller list even when the visible rows change during scrolling.
    fn register(&mut self, row: &SettingRow, control: SettingControl<'_>) {
        match control {
            SettingControl::SectionHeader(..) => {}
            SettingControl::Toggle(_, action) => self.list_targets.push((row.bounds, action)),
            SettingControl::Button(_, action, _) | SettingControl::TextField { action, .. } => {
                self.list_targets.push((row.control, action));
            }
            SettingControl::Slider {
                minus_action,
                plus_action,
                ..
            } => {
                let [minus, _, plus] = row.adjuster();
                self.list_targets.push((minus, minus_action));
                self.list_targets.push((plus, plus_action));
            }
        }
    }

    fn picker(&mut self, ui: &mut Ui, x: f32, y: f32, w: f32, style: ControlStyle) {
        let width = (w - 10.0) * 0.5;
        for (i, (choice, sub)) in [
            (
                ControlStyle::Mcpe,
                tr("Vanilla touch sprites, D-Pad & thumbstick"),
            ),
            (
                ControlStyle::GoyControl,
                tr("Custom multi-bind HUD, macros & pass-through"),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let left = x + i as f32 * (width + 10.0);
            let rect = [left, y, width, 66.0];
            let action = Action::SelectControlMode(choice);
            self.list_targets.push((rect, action));
            let Some(hit) = ui.clip_rect(rect) else {
                continue;
            };
            self.targets.push((hit, action));
            let selected = choice == style;
            let tint = if selected { my3_accent() } else { my3_muted() };
            ui.rounded(
                left,
                y,
                width,
                66.0,
                14.0,
                if selected {
                    my3_accent_soft()
                } else {
                    my3_surface()
                },
            );
            ui.border(
                left,
                y,
                width,
                66.0,
                14.0,
                if selected { tint } else { my3_border() },
            );
            ui.stroke_rounded(left + 12.0, y + 13.0, 16.0, 16.0, 8.0, 1.8, tint);
            if selected {
                ui.rounded(left + 16.0, y + 17.0, 8.0, 8.0, 4.0, tint);
            }
            ui.text_clipped(
                Face::SemiBold,
                if width < 190.0 { 13.0 } else { 14.5 },
                left + 36.0,
                y + 10.0,
                width - 46.0,
                my3_text(),
                tr(choice.label()),
            );
            ui.text_clipped(
                Face::Regular,
                11.5,
                left + 12.0,
                y + 36.0,
                width - 24.0,
                my3_muted(),
                sub,
            );
        }
    }

    fn card(
        &mut self,
        ui: &mut Ui,
        row: &SettingRow,
        title: &str,
        subtitle: &str,
        control: SettingControl<'_>,
    ) {
        let [x, y, w, h] = row.bounds;
        if let SettingControl::SectionHeader(badge, icon) = control {
            ui.rounded(x + 2.0, y + 14.0, 34.0, 34.0, 11.0, my3_accent_soft());
            ui.icon(icon, x + 10.0, y + 22.0, 18.0, my3_accent());
            let mut room = w - 54.0;
            if w >= 500.0 {
                let bw = (ui.measure(Face::SemiBold, 10.5, badge) + 22.0).clamp(64.0, 124.0);
                let bx = x + w - bw - 4.0;
                ui.rounded(bx, y + 19.0, bw, 24.0, 12.0, my3_accent_soft());
                ui.centered_fit(
                    Face::SemiBold,
                    10.5,
                    [bx + 6.0, y + 19.0, bw - 12.0, 24.0],
                    my3_accent(),
                    badge,
                );
                room -= bw + 10.0;
            }
            ui.text_clipped(
                Face::SemiBold,
                13.0,
                x + 46.0,
                y + 10.0,
                room,
                my3_accent(),
                title,
            );
            ui.text_clipped(
                Face::Regular,
                11.5,
                x + 46.0,
                y + 32.0,
                room,
                my3_muted(),
                subtitle,
            );
            return;
        }
        ui.rounded(x, y, w, h, 14.0, my3_surface());
        ui.text_clipped(
            Face::SemiBold,
            15.0,
            x + 16.0,
            y + 9.0,
            row.caption_w,
            my3_text(),
            title,
        );
        if row.two_lines && ui.measure(Face::Regular, 12.0, subtitle) > row.caption_w {
            let lines = wrap_text_lines(ui, Face::Regular, 12.0, subtitle, row.caption_w);
            for (i, line) in lines.iter().take(2).enumerate() {
                ui.text_clipped(
                    Face::Regular,
                    12.0,
                    x + 16.0,
                    y + 31.0 + 16.0 * i as f32,
                    row.caption_w,
                    my3_muted(),
                    line,
                );
            }
        } else {
            ui.text_clipped(
                Face::Regular,
                12.0,
                x + 16.0,
                y + 32.0,
                row.caption_w,
                my3_muted(),
                subtitle,
            );
        }

        match control {
            SettingControl::SectionHeader(..) => {}
            SettingControl::Toggle(on, action) => {
                let elapsed = self
                    .feedback
                    .filter(|(last, _)| *last == action)
                    .map(|(_, start)| start.elapsed());
                toggle(ui, row.bounds, on, elapsed);
                if let Some(c) = ui.clip_rect(row.bounds) {
                    self.targets.push((c, action));
                }
            }
            SettingControl::Button(label, action, accent) => {
                button(ui, self.targets, row.control, label, action, accent);
            }
            SettingControl::TextField {
                label,
                value,
                hint,
                active,
                action,
            } => {
                let [cx, cy, cw, ch] = row.control;
                ui.text_field(cx, cy, cw, ch, label, value, hint, active);
                if let Some(c) = ui.clip_rect(row.control) {
                    self.targets.push((c, action));
                }
            }
            SettingControl::Slider {
                value_label,
                fraction,
                minus_action,
                plus_action,
            } => {
                let [minus, track, plus] = row.adjuster();
                let [tx, ty, tw, th] = track;
                ui.rounded(tx, ty, tw, th, 12.0, my3_surface_high());
                ui.centered_fit(
                    Face::SemiBold,
                    12.0,
                    [tx + 4.0, ty + 2.0, tw - 8.0, 20.0],
                    my3_text(),
                    value_label,
                );
                let bar_x = tx + 10.0;
                let bar_y = ty + 27.0;
                let bar_w = tw - 20.0;
                let fill = bar_w * fraction.clamp(0.0, 1.0);
                ui.rounded(bar_x, bar_y, bar_w, 5.0, 2.5, my3_border());
                if fill > 0.0 {
                    ui.rounded(bar_x, bar_y, fill, 5.0, 2.5, my3_accent());
                }
                ui.rounded(
                    bar_x + fill - 5.5,
                    bar_y - 3.0,
                    11.0,
                    11.0,
                    5.5,
                    my3_accent(),
                );
                if let Some(c) = ui.clip_rect(track) {
                    self.sliders.push(SliderTrack {
                        hit: c,
                        action: minus_action,
                        bar_x,
                        bar_w,
                    });
                }
                button(ui, self.targets, minus, "−", minus_action, false);
                button(ui, self.targets, plus, "+", plus_action, false);
            }
        }
    }
}
