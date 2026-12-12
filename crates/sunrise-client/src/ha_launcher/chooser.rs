//! Explicit, scrollable selections. Values never cycle on repeated button taps.
use super::{
    Launcher,
    pages::{Action, button_rounded, wrap_text_lines},
};
use crate::ha_launcher::catalog::RendererMode;
use crate::ha_launcher::client::android_display::DisplayOption;
use crate::ha_launcher::client::ui_theme::{
    Face, Icon, Ui,
    color::{self, with_alpha},
};
use crate::ha_launcher::i18n::{LauncherLanguage, tr, trf};

pub(super) enum Kind {
    Display(DisplayOption),
    WorkerLimit,
    Renderer,
    RenderScale,
    Profile,
    InputHost,
    UiScale,
    Language,
    ControlProfile,
}
pub(super) struct Chooser {
    title: &'static str,
    help: &'static str,
    device: Option<String>,
    choices: Vec<(String, String, Action, bool)>,
    /// Starling: a Delete at the right of a choice (a profile's), by its index.
    deletes: Vec<Option<Action>>,
    pub scroll: f32,
    reveal_index: Option<usize>,
}
impl Launcher {
    pub(super) fn open_chooser(&mut self, kind: Kind) {
        crate::ha_launcher::platform::hide();
        self.catalog.editing = None;
        let device = if matches!(kind, Kind::Renderer) {
            self.renderer.as_ref().map(|r| {
                trf(
                    "GPU: {name} / {driver} {info}",
                    &[
                        ("name", &r.info.name),
                        ("driver", &r.info.driver),
                        ("info", &r.info.driver_info),
                    ],
                )
            })
        } else {
            None
        };
        let c = &self.catalog.config;
        let mut deletes = Vec::new();
        let (title, help, choices) = match kind {
            Kind::Display(option) => {
                let current = option.value(&c.game_settings(&self.home));
                (
                    tr(option.name()),
                    tr("Saved for the selected game instance."),
                    (0..=option.max())
                        .map(|value| (
                            tr(option.choice_name(value)).into(),
                            String::new(),
                            Action::ChooseDisplay(option, value),
                            current == value,
                        ))
                        .collect(),
                )
            }
            Kind::WorkerLimit => (
                tr("Chunk worker limit"),
                tr("Ceiling for generation and meshing workers, not all app threads. Lower values can reduce CPU contention but slow loading. Applies on next Play."),
                (0..=64u32)
                    .map(|limit| {
                        (
                            if limit == 0 {
                                tr("No additional limit").into()
                            } else {
                                trf("{count} worker(s)", &[("count", &limit.to_string())])
                            },
                            String::new(),
                            Action::ChooseWorkerLimit(limit),
                            c.worker_limit == limit,
                        )
                    })
                    .collect(),
            ),
            Kind::RenderScale => {
                let current = c.game_render_scale(&self.home).percent();
                let mut choices: Vec<_> = crate::ha_launcher::display::RenderScale::PRESETS
                    .into_iter()
                    .map(|percent| {
                        (
                            format!("{percent}%"),
                            if percent == 100 {
                                tr("Native resolution").into()
                            } else if percent > 100 {
                                tr("Higher 3D rendering resolution").into()
                            } else {
                                tr("Lower 3D rendering resolution").into()
                            },
                            Action::ChooseRenderScale(crate::ha_launcher::display::RenderScale::new(percent)),
                            current == percent,
                        )
                    })
                    .collect();
                choices.push((
                    tr("Custom percentage...").into(),
                    tr("Enter a value from 25 to 200").into(),
                    Action::Field("render_scale"),
                    false,
                ));
                (
                    tr("Client resolution"),
                    tr("Small screens retain a usable menu size."),
                    choices,
                )
            }
            Kind::InputHost => (
                tr("Input mode"),
                tr("Mouse mode uses a physical keyboard. Touch mode keeps the Android keyboard."),
                crate::ha_launcher::catalog::InputHost::ALL
                    .into_iter()
                    .map(|mode| {
                        (
                            tr(mode.label()).into(),
                            String::new(),
                            Action::ChooseInputHost(mode),
                            c.input_host == mode,
                        )
                    })
                    .collect(),
            ),
            Kind::Renderer => (
                tr("Rendering mode"),
                tr("Uses the system GPU driver. Applies on the next game launch."),
                vec![
                    (
                        tr("OpenGL ES / experimental").into(),
                        tr("For older GPUs. Requires ES 3.0+ and sufficient driver limits.").into(),
                        Action::ChooseRenderer(RendererMode::OpenGl),
                        c.renderer == RendererMode::OpenGl,
                    ),
                    (
                        tr("Vulkan / GPU batching").into(),
                        tr("Optimized Vulkan pipeline with per-page draw batching and high-throughput chunk streaming.").into(),
                        Action::ChooseRenderer(RendererMode::Vulkan),
                        c.renderer == RendererMode::Vulkan,
                    ),
                    (
                        tr("Vulkan / compatibility").into(),
                        tr("Standard Vulkan rendering path with direct per-section draws.")
                            .into(),
                        Action::ChooseRenderer(RendererMode::VulkanCompatibility),
                        c.renderer == RendererMode::VulkanCompatibility,
                    ),
                ],
            ),
            Kind::Profile => {
                let mut ids = vec![0, c.profile];
                ids.extend(
                    std::fs::read_dir(self.home.join("profiles"))
                        .into_iter()
                        .flatten()
                        .flatten()
                        .filter(|e| e.path().is_dir())
                        .filter_map(|e| {
                            e.file_name()
                                .to_str()?
                                .strip_prefix("profile-")?
                                .parse::<u32>()
                                .ok()
                        }),
                );
                ids.sort_unstable();
                ids.dedup();
                let next = ids.last().copied().unwrap_or(0).checked_add(1);
                // Every profile but the game folder itself (0) can be deleted.
                deletes = ids
                    .iter()
                    .map(|&id| (id != 0).then_some(Action::DeleteProfile(id)))
                    .collect();
                let mut choices: Vec<_> = ids
                    .into_iter()
                    .map(|id| {
                        (
                            // As the Play page counts them: Profile 1 is the game folder (0).
                            trf("Profile {n}", &[("n", &(id + 1).to_string())]),
                            if id == 0 {
                                tr("Default profile").into()
                            } else {
                                tr("Separate saves, mods and packs").into()
                            },
                            Action::ChooseProfile(id),
                            id == c.profile,
                        )
                    })
                    .collect();
                if let Some(id) = next {
                    choices.push((
                        tr("Create profile").into(),
                        trf("Create Profile {n}", &[("n", &(id + 1).to_string())]),
                        Action::ChooseProfile(id),
                        false,
                    ));
                }
                (
                    tr("Choose profile"),
                    tr("Each profile keeps its own game settings and saves."),
                    choices,
                )
            }
            Kind::UiScale => (
                tr("Launcher UI scale"),
                tr("Adapts the launcher to your phone's DPI. Increase or decrease if touch controls and text feel too small or too large."),
                [
                    (
                        0u32,
                        "Auto (Phone DPI)",
                        "Automatically matches your display's DPI density",
                    ),
                    (85, "85% (Compact)", "Fits more rows on screen"),
                    (100, "100% (Default DPI)", "Standard phone DPI scaling"),
                    (115, "115% (Large)", "Larger buttons, cards and text"),
                    (
                        130,
                        "130% (Extra Large)",
                        "Maximum touch comfort on high-DPI phones",
                    ),
                ]
                .into_iter()
                .map(|(pct, title, desc)| {
                    (
                        tr(title).into(),
                        tr(desc).into(),
                        Action::ChooseUiScale(pct),
                        c.ui_scale_percent == pct,
                    )
                })
                .collect(),
            ),
            Kind::Language => (
                tr("Language"),
                tr("Changes the launcher interface and syncs the active profile's game language."),
                LauncherLanguage::ALL
                    .into_iter()
                    .map(|language| {
                        (
                            language.native_name().into(),
                            language.description().into(),
                            Action::ChooseLanguage(language),
                            c.language == language,
                        )
                    })
                    .collect(),
            ),
            Kind::ControlProfile => {
                let game_home = c.game_home(&self.home);
                let touch = crate::ha_launcher::client::touch::Settings::load_from(
                    &game_home.join("sunrise-touch.json"),
                );
                let style = touch.control_style;
                let presets = crate::ha_launcher::client::touch::Settings::list_presets(&game_home, style);
                let choices = presets
                    .into_iter()
                    .enumerate()
                    .map(|(idx, meta)| {
                        let active = touch.preset_id.eq_ignore_ascii_case(&meta.id);
                        let mut title = tr(&meta.name).to_owned();
                        if meta.is_default {
                            title.push_str("  [");
                            title.push_str(tr("Protected"));
                            title.push(']');
                        }
                        let sub = format!(
                            "{}  •  controls/{}/{}.json",
                            tr(&meta.description),
                            style.storage_subdir(),
                            meta.id
                        );
                        (title, sub, Action::ChooseControlProfile(idx as u32), active)
                    })
                    .collect();
                (
                    match style {
                        crate::ha_launcher::client::touch::ControlStyle::Mcpe => {
                            tr("MCPE Control Presets")
                        }
                        crate::ha_launcher::client::touch::ControlStyle::GoyControl => {
                            tr("GoyControl Control Presets")
                        }
                    },
                    match style {
                        crate::ha_launcher::client::touch::ControlStyle::Mcpe => {
                            tr("Independent MCPE presets stored in controls/mcpe/. Default is protected.")
                        }
                        crate::ha_launcher::client::touch::ControlStyle::GoyControl => {
                            tr("Independent GoyControl presets stored in controls/goycontrol/. Default is protected.")
                        }
                    },
                    choices,
                )
            }
        };
        let reveal_index = choices.iter().position(|(_, _, _, selected)| *selected);
        if self.pending_focus.is_some()
            && let Some(i) = reveal_index
        {
            self.pending_focus = Some(choices[i].2);
        }
        self.chooser = Some(Chooser {
            title,
            help,
            choices,
            deletes,
            device,
            scroll: 0.0,
            reveal_index,
        });
    }
}
impl Chooser {
    pub(super) fn confirm_delete(name: String) -> Self {
        Self {
            title: tr("Remove add-on?"),
            help: tr("Deletes only the selected file from this profile. This cannot be undone."),
            device: Some(name),
            choices: vec![
                (
                    tr("Remove").into(),
                    String::new(),
                    Action::ConfirmDeleteLocal,
                    false,
                ),
                (tr("Cancel").into(), String::new(), Action::Dismiss, true),
            ],
            deletes: Vec::new(),
            scroll: 0.0,
            reveal_index: None,
        }
    }
    /// Starling: deleting profile `id` (its folder: worlds, mods, packs, settings) asks first;
    /// Cancel goes back to the profiles.
    pub(super) fn confirm_delete_profile(id: u32) -> Self {
        let num = (id + 1).to_string();
        Self {
            title: tr("Delete profile?"),
            help: tr("Deletes its worlds, mods, packs and settings. This cannot be undone."),
            device: Some(trf("Profile {n}", &[("n", &num)])),
            choices: vec![
                (
                    tr("Delete").into(),
                    trf("Delete Profile {n} for good", &[("n", &num)]),
                    Action::ConfirmDeleteProfile(id),
                    false,
                ),
                (
                    tr("Cancel").into(),
                    tr("Back to the profiles").into(),
                    Action::Profile,
                    true,
                ),
            ],
            deletes: Vec::new(),
            scroll: 0.0,
            reveal_index: None,
        }
    }
    /// Draw and register rows together so controller navigation follows the sheet
    /// during its entrance, including the off-screen rows reached by scrolling.
    pub(super) fn draw(
        &mut self,
        ui: &mut Ui,
        targets: &mut Vec<([f32; 4], Action)>,
        list: &mut Vec<([f32; 4], Action)>,
        motion: f32,
    ) -> Option<[f32; 3]> {
        targets.clear();
        list.clear();
        let theme = crate::ha_launcher::client::ui_theme::active_theme();
        let slide = (1.0 - motion) * 14.0;
        ui.fill(
            0.0,
            0.0,
            ui.w,
            ui.h,
            with_alpha(color::hex(0x080813, 190), motion.max(0.25)),
        );
        let confirmation = self.choices.first().is_some_and(|(_, _, action, _)| {
            matches!(
                action,
                Action::ConfirmDeleteLocal | Action::ConfirmDeleteProfile(_)
            )
        });
        let width = (ui.w - 32.0).min(if confirmation { 464.0 } else { 632.0 });
        let x = (ui.w - width) * 0.5;
        let left = x + 16.0;
        let inner = width - 32.0;
        let help = wrap_text_lines(ui, Face::Regular, 13.0, self.help, inner);
        let header =
            66.0 + help.len() as f32 * 19.0 + if self.device.is_some() { 24.0 } else { 0.0 };
        let row_step = 66.0;
        let rows_h = self.choices.len() as f32 * row_step;
        let height = (header + if confirmation { 60.0 } else { rows_h + 10.0 }).min(ui.h - 32.0);
        let y = (ui.h - height) * 0.5 + slide;
        ui.rounded(x, y, width, height, 20.0, theme.bg_solid);
        ui.border(x, y, width, height, 20.0, theme.border);
        ui.text_clipped(
            Face::SemiBold,
            19.0,
            left,
            y + 15.0,
            inner - if confirmation { 0.0 } else { 48.0 },
            theme.text_primary,
            self.title,
        );
        for (i, line) in help.iter().enumerate() {
            ui.text_clipped(
                Face::Regular,
                13.0,
                left,
                y + 48.0 + 19.0 * i as f32,
                inner,
                theme.text_muted,
                line,
            );
        }
        let top = y + header;
        if let Some(device) = &self.device {
            ui.text_clipped(
                Face::Medium,
                13.0,
                left,
                top - 34.0,
                inner,
                theme.text_primary,
                device,
            );
        }

        // A confirmation is a pair of actions, never a preselected option.
        if confirmation {
            let bw = (inner - 12.0) * 0.5;
            let by = y + height - 58.0;
            let (label, _, confirm, _) = &self.choices[0];
            let (cancel_label, _, cancel, _) = &self.choices[1];
            button_rounded(
                ui,
                targets,
                [left, by, bw, 42.0],
                cancel_label,
                *cancel,
                false,
                12.0,
            );
            let danger = [left + bw + 12.0, by, bw, 42.0];
            ui.rounded(
                danger[0],
                by,
                bw,
                42.0,
                12.0,
                with_alpha(theme.danger, 0.14),
            );
            ui.centered_fit(Face::SemiBold, 14.0, danger, theme.danger, label);
            targets.push((danger, *confirm));
            return None;
        }
        let close = [x + width - 52.0, y + 9.0, 42.0, 40.0];
        ui.rounded(close[0], close[1], 42.0, 40.0, 12.0, theme.surface_bright);
        ui.icon(
            Icon::Close,
            close[0] + 11.0,
            close[1] + 10.0,
            20.0,
            theme.text_primary,
        );
        targets.push((close, Action::Dismiss));

        let bottom = y + height - 10.0;
        let maximum = (rows_h - (bottom - top)).max(0.0);
        if let Some(i) = self.reveal_index.take() {
            self.scroll = (i as f32 + 0.5) * row_step - (bottom - top) * 0.5;
        }
        self.scroll = self.scroll.clamp(0.0, maximum);
        ui.set_clip(Some([left, top, inner, (bottom - top).max(1.0)]));
        for (i, (label, detail, action, selected)) in self.choices.iter().enumerate() {
            let ry = top + i as f32 * row_step - self.scroll;
            let delete = self.deletes.get(i).copied().flatten();
            let reserve = if delete.is_some() { 56.0 } else { 0.0 };
            let row = [left, ry, inner - reserve, 60.0];
            list.push((row, *action));
            let remove = [left + inner - 50.0, ry + 9.0, 42.0, 42.0];
            if let Some(delete) = delete {
                list.push((remove, delete));
            }
            let Some(hit) = ui.clip_rect(row) else {
                continue;
            };
            targets.push((hit, *action));
            ui.rounded(
                left,
                ry,
                inner,
                60.0,
                12.0,
                if *selected {
                    theme.surface_selected
                } else {
                    theme.surface
                },
            );
            if *selected {
                ui.icon(Icon::Check, left + 10.0, ry + 20.0, 20.0, theme.accent);
            } else {
                ui.stroke_rounded(
                    left + 13.0,
                    ry + 23.0,
                    14.0,
                    14.0,
                    7.0,
                    1.5,
                    theme.text_muted,
                );
            }
            let room = row[2] - 48.0;
            ui.text_clipped(
                Face::SemiBold,
                15.0,
                left + 38.0,
                ry + if detail.is_empty() { 19.0 } else { 8.0 },
                room,
                theme.text_primary,
                label,
            );
            ui.text_clipped(
                Face::Regular,
                12.5,
                left + 38.0,
                ry + 31.0,
                room,
                theme.text_muted,
                detail,
            );
            if let Some(delete) = delete
                && let Some(hit) = ui.clip_rect(remove)
            {
                ui.rounded(
                    remove[0],
                    remove[1],
                    42.0,
                    42.0,
                    11.0,
                    with_alpha(theme.danger, 0.12),
                );
                ui.icon(
                    Icon::Trash,
                    remove[0] + 11.0,
                    remove[1] + 11.0,
                    20.0,
                    theme.danger,
                );
                targets.push((hit, delete));
            }
        }
        ui.set_clip(None);
        if maximum > 0.0 && bottom > top {
            let visible = bottom - top;
            let thumb = (visible * visible / rows_h).max(16.0).min(visible);
            ui.rounded(
                x + width - 9.0,
                top + (visible - thumb) * self.scroll / maximum,
                3.0,
                thumb,
                1.5,
                theme.text_muted,
            );
        }
        Some([top, bottom, maximum])
    }
}
