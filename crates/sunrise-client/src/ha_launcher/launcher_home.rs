//! Shared chrome and Play. All coordinates use the same dp space as touch hit testing.
use super::*;
use crate::ha_launcher::client::content_files::Kind;
use crate::ha_launcher::skin_head::AvatarHead as _;
use std::sync::OnceLock;

impl Launcher {
    pub(super) fn draw_chrome(&mut self, ui: &mut Ui, layout: &Layout) {
        let w = ui.w;
        let theme = crate::ha_launcher::client::ui_theme::active_theme();
        let edge = if layout.dock { 12.0 } else { 18.0 };
        // A little pixel starling in flight, with the wing picked out in the current accent.
        let x = edge;
        let y = 16.0;
        for (i, (start, width)) in [
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 4),
            (5, 7),
            (3, 8),
            (1, 8),
            (0, 3),
            (4, 3),
            (4, 2),
        ]
        .into_iter()
        .enumerate()
        {
            ui.fill(
                x + start as f32 * 2.4,
                y + i as f32 * 2.4,
                width as f32 * 2.4,
                2.4,
                if i < 4 || i > 7 {
                    theme.accent
                } else {
                    theme.text_primary
                },
            );
        }
        ui.fill(x + 21.6, y + 7.2, 4.8, 2.4, theme.text_primary);
        ui.text(
            Face::SemiBold,
            18.0,
            x + 36.0,
            14.0,
            theme.text_primary,
            tr("Starling"),
        );
        let account = self
            .login
            .profile
            .as_deref()
            .unwrap_or(&self.catalog.config.name);
        let account_label = if self.login.needs_sign_in() {
            tr("Sign in")
        } else {
            account
        };
        let account_w = (ui.measure(Face::Medium, 13.5, account_label) + 66.0)
            .clamp(112.0, 204.0)
            .min((w - 192.0).max(64.0));
        let ax = w - edge - account_w;
        let controls = tr("Controls");
        let label_w = ui.measure(Face::Medium, 13.0, controls);
        let show_label = ax - edge > 184.0 + label_w;
        let cw = if show_label { label_w + 48.0 } else { 40.0 };
        let cx = ax - cw - 8.0;
        if cx > edge + 170.0 {
            ui.text_clipped(
                Face::Mono,
                11.0,
                x + 118.0,
                20.0,
                cx - x - 126.0,
                theme.text_muted,
                &self.app_version,
            );
        }
        ui.rounded(cx, 8.0, cw, 40.0, 12.0, theme.surface);
        ui.icon(Icon::Gamepad, cx + 10.0, 18.0, 20.0, theme.text_primary);
        if show_label {
            ui.text(
                Face::Medium,
                13.0,
                cx + 36.0,
                18.0,
                theme.text_primary,
                controls,
            );
        }
        self.targets
            .push(([cx, 8.0, cw, 40.0], Action::OpenControlEditor));
        ui.rounded(ax, 8.0, account_w, 40.0, 12.0, theme.surface_bright);
        ui.avatar_head_2d(ax + 6.0, 14.0, 28.0, account);
        if self.login.signed_in {
            ui.rounded(ax + 25.0, 33.0, 10.0, 10.0, 5.0, theme.surface);
            ui.rounded(ax + 27.0, 35.0, 6.0, 6.0, 3.0, theme.success);
        }
        ui.text_clipped(
            Face::Medium,
            13.5,
            ax + 40.0,
            18.0,
            account_w - 64.0,
            theme.text_primary,
            account_label,
        );
        ui.icon(
            Icon::ChevronDown,
            ax + account_w - 21.0,
            21.0,
            14.0,
            theme.text_muted,
        );
        self.targets
            .push(([ax, 8.0, account_w, 40.0], Action::Account));

        if layout.dock {
            ui.fill(0.0, layout.bottom, w, 1.0, theme.border);
        } else {
            ui.fill(
                layout.content_x - edge,
                64.0,
                1.0,
                ui.h - 80.0,
                theme.border,
            );
        }
        let location = self.anim.nav.value.clamp(0.0, (Page::ALL.len() - 1) as f32);
        let [nx, ny, nw, nh] = layout.indicator(location);
        ui.rounded(nx, ny + 3.0, nw, nh - 6.0, 12.0, theme.surface_selected);
        if !layout.dock {
            ui.rounded(nx, ny + nh * 0.3, 3.0, nh * 0.4, 1.5, theme.accent);
        }
        for (i, page) in Page::ALL.into_iter().enumerate() {
            let rect = layout.slot(i);
            let [x, y, width, height] = rect;
            let selected = page == self.catalog.page;
            let face = if selected {
                Face::SemiBold
            } else {
                Face::Medium
            };
            let fg = if selected {
                theme.text_primary
            } else {
                theme.text_muted
            };
            let tint = if selected { theme.accent } else { fg };
            let lift = if selected {
                self.anim.rise.value * 0.24
            } else {
                0.0
            };
            if layout.dock && height < 50.0 {
                ui.icon(
                    page_icon(page),
                    x + width * 0.5 - 10.0,
                    y + height * 0.5 - 10.0 + lift,
                    20.0,
                    tint,
                );
            } else if layout.dock {
                ui.icon(
                    page_icon(page),
                    x + width * 0.5 - 10.0,
                    y + 7.0 + lift,
                    20.0,
                    tint,
                );
                let label = if page == Page::Packs {
                    tr("Packs")
                } else {
                    page.name()
                };
                ui.centered_fit(face, 10.5, [x, y + 26.0, width, 20.0], fg, label);
            } else {
                ui.icon(
                    page_icon(page),
                    x + 12.0,
                    y + height * 0.5 - 10.0 + lift,
                    20.0,
                    tint,
                );
                let size = if width < 140.0 { 12.5 } else { 13.5 };
                ui.text_clipped(
                    face,
                    size,
                    x + 38.0,
                    y + height * 0.5 - 10.0,
                    width - 42.0,
                    fg,
                    page.name(),
                );
            }
            self.targets.push((rect, Action::Page(page)));
        }
    }

    pub(super) fn draw_home(&mut self, ui: &mut Ui, layout: &Layout, installed: bool) {
        let [mut art, mut profile, mut play] = layout.home();
        let content = layout.profile_content(play);
        let rise = self.anim.rise.value;
        art[1] += rise * 0.5;
        profile[1] += rise * 0.75;
        play[1] += rise * 0.75;
        let [x, y, w, h] = art;
        landscape(ui, art);
        let small = w < 420.0 || h < 140.0;
        let pad = if small { 16.0 } else { 24.0 };
        let title_size = if small { 26.0 } else { 36.0 };
        let white = color::hex(0xffffff, 255);
        let needs_sign_in = self.login.needs_sign_in();
        let status = if needs_sign_in {
            tr("Sign in to play")
        } else if installed {
            tr("Ready to play")
        } else {
            tr("Setup required")
        };
        if h >= 126.0 {
            let sw = ui.measure(Face::Medium, 12.0, status) + 38.0;
            ui.rounded(x + pad, y + pad, sw, 26.0, 13.0, color::hex(0x101329, 210));
            ui.rounded(
                x + pad + 11.0,
                y + pad + 10.0,
                6.0,
                6.0,
                3.0,
                color::hex(
                    if installed && !needs_sign_in {
                        0x80e5b3
                    } else {
                        0xffcd85
                    },
                    255,
                ),
            );
            ui.text(
                Face::Medium,
                12.0,
                x + pad + 24.0,
                y + pad + 4.0,
                white,
                status,
            );
        }
        let baseline = y + h - pad - 18.0;
        ui.text(
            Face::SemiBold,
            title_size,
            x + pad,
            baseline - title_size * 1.35,
            white,
            tr("Minecraft"),
        );
        ui.text(
            Face::Medium,
            13.5,
            x + pad,
            baseline,
            color::hex(0xeeeaff, 255),
            tr("Java Edition 26.3"),
        );

        let [px, py, pw, ph] = profile;
        ui.rounded(px, py, pw, ph, 15.0, my3_surface_high());
        let title = trf(
            "Profile {n}",
            &[("n", &(self.catalog.config.profile + 1).to_string())],
        );
        let tx = if pw > 230.0 {
            ui.icon(
                Icon::Packs,
                px + 14.0,
                py + ph * 0.5 - 11.0,
                22.0,
                my3_muted(),
            );
            px + 48.0
        } else {
            px + 12.0
        };
        let tw = px + pw - tx - 36.0;
        ui.text_clipped(
            Face::SemiBold,
            15.0,
            tx,
            py + ph * 0.5 - 20.0,
            tw,
            my3_text(),
            &title,
        );
        ui.text_clipped(
            Face::Regular,
            12.0,
            tx,
            py + ph * 0.5 + 2.0,
            tw,
            my3_muted(),
            self.catalog.config.renderer.label(),
        );
        ui.icon(
            Icon::ChevronDown,
            px + pw - 28.0,
            py + ph * 0.5 - 8.0,
            16.0,
            my3_muted(),
        );

        let [bx, by, bw, bh] = play;
        if self.launching {
            ui.rounded(bx, by, bw, bh, 15.0, my3_accent_soft());
            ui.centered_fit(
                Face::SemiBold,
                14.0,
                play,
                my3_text(),
                if installed {
                    tr("Starting Starling…")
                } else {
                    tr("Opening setup…")
                },
            );
            if !reduced_motion() {
                let t = self.anim.shimmer_phase;
                let travel = (bw - 32.0) * 0.65;
                ui.rounded(
                    bx + 16.0 + travel * t,
                    by + bh - 9.0,
                    bw - 32.0 - travel,
                    3.0,
                    1.5,
                    my3_accent(),
                );
            }
            return;
        }
        self.targets.push((profile, Action::Profile));
        let (label, icon) = if needs_sign_in {
            (tr("Sign in"), Icon::MicrosoftGrid)
        } else if self.error.is_some() {
            (tr("Try again"), Icon::Redo)
        } else if installed {
            (tr("Play"), Icon::Play)
        } else {
            (tr("Set up Starling"), Icon::ArrowRight)
        };
        let size = if installed { 18.0 } else { 16.0 };
        let text_w = ui.measure(Face::SemiBold, size, label);
        ui.rounded(bx, by, bw, bh, 15.0, my3_accent());
        if text_w + 60.0 <= bw {
            let left = bx + (bw - text_w - 30.0) * 0.5;
            ui.icon(icon, left, by + bh * 0.5 - 11.0, 22.0, my3_on_accent());
            ui.text(
                Face::SemiBold,
                size,
                left + 30.0,
                by + (bh - size * 1.45) * 0.5,
                my3_on_accent(),
                label,
            );
        } else {
            ui.centered_fit(Face::SemiBold, 13.0, play, my3_on_accent(), label);
        }
        self.targets.push((play, Action::Play));
        if let Some([x, y, w, h]) = content {
            self.draw_profile_content(ui, [x, y + rise * 0.75, w, h]);
        }
    }

    fn draw_profile_content(&mut self, ui: &mut Ui, [x, y, w, h]: [f32; 4]) {
        ui.text(
            Face::SemiBold,
            14.5,
            x,
            y,
            my3_text(),
            tr("In this profile"),
        );
        let width = (w - 16.0) / 3.0;
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            let (icon, label, page) = match kind {
                Kind::Mods => (Icon::Mods, tr("Mods"), Page::Mods),
                Kind::Packs => (Icon::Packs, tr("Packs"), Page::Packs),
                Kind::Shaders => (Icon::Shaders, tr("Shaders"), Page::Shaders),
            };
            let mut active = 0usize;
            let mut count = 0;
            for item in self.catalog.local.iter().filter(|item| item.kind == kind) {
                count += 1;
                active += usize::from(item.enabled);
            }
            let (caption, action) = if count > 0 {
                (
                    trf(
                        "{active} of {count} active",
                        &[
                            ("active", &active.to_string()),
                            ("count", &count.to_string()),
                        ],
                    ),
                    Action::ProfileLibrary(kind),
                )
            } else {
                (tr("Open catalog").to_owned(), Action::BrowseCatalog(page))
            };
            let left = x + i as f32 * (width + 8.0);
            let top = y + 28.0;
            let rect = [left, top, width, h - 28.0];
            ui.rounded(left, top, width, rect[3], 14.0, my3_surface());
            ui.icon(icon, left + 10.0, top + 8.0, 18.0, my3_accent());
            ui.icon(
                Icon::ArrowRight,
                left + width - 25.0,
                top + 9.0,
                16.0,
                my3_muted(),
            );
            ui.text_clipped(
                Face::SemiBold,
                13.5,
                left + 10.0,
                top + 30.0,
                width - 16.0,
                my3_text(),
                label,
            );
            ui.text_clipped(
                Face::Regular,
                11.5,
                left + 10.0,
                top + 51.0,
                width - 16.0,
                my3_muted(),
                &caption,
            );
            self.targets.push((rect, action));
        }
    }
}

pub(super) fn landscape(ui: &mut Ui, rect: [f32; 4]) {
    // Decode once. The existing atlas cache owns the GPU copy and re-uploads
    // after a surface loss. The dark left edge keeps the title legible in both themes.
    static DUSK: OnceLock<Option<image::RgbaImage>> = OnceLock::new();
    static DAYBREAK: OnceLock<Option<image::RgbaImage>> = OnceLock::new();
    let light = crate::ha_launcher::client::ui_theme::active_theme().is_light;
    let (cache, key, png): (_, _, &[u8]) = if light {
        (
            &DAYBREAK,
            "starling/daybreak",
            include_bytes!("daybreak.png"),
        )
    } else {
        (&DUSK, "starling/dusk", include_bytes!("dusk.png"))
    };
    let image = cache.get_or_init(|| {
        image::load_from_memory(png)
            .ok()
            .map(|img| img.into_rgba8())
    });
    let [x, y, w, h] = rect;
    if let Some(image) = image {
        let [left, top, width, height] = layout::crop(image.dimensions(), w, h);
        let radius = height as f32 * 0.075;
        let drawn = ui.cached_image(key, [width, height], radius, rect, || {
            let mut pixels = image::imageops::crop_imm(image, left, top, width, height).to_image();
            for (x, y, pixel) in pixels.enumerate_pixels_mut() {
                let u = x as f32 / width as f32;
                let v = y as f32 / height as f32;
                let left = (0.32 + v * 0.62) * (1.0 - u * 1.36).max(0.0);
                let bottom = ((v - 0.28) * 1.55).clamp(0.0, 0.82) * (2.1 - u * 2.4).clamp(0.0, 1.0);
                let shade = left.max(if light { bottom } else { bottom * 0.55 });
                for (channel, ink) in pixel.0.iter_mut().zip([11.0, 12.0, 33.0]) {
                    let base = *channel as f32;
                    *channel = (base + (ink - base) * shade) as u8;
                }
            }
            pixels.into_raw()
        });
        if drawn {
            return;
        }
    }
    ui.rounded(x, y, w, h, 16.0, color::hex(0x222141, 255));
}
