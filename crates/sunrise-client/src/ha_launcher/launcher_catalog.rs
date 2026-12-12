//! Catalog filters, projects and pagination.
use super::*;

fn row_rects(x: f32, y: f32, w: f32) -> ([f32; 4], [f32; 4]) {
    (
        [x, y, w - 118.0, 66.0],
        [x + w - 110.0, y + 14.0, 100.0, 38.0],
    )
}

fn project_row(
    ui: &mut Ui,
    catalog: &Catalog,
    rect: [f32; 4],
    fallback: Icon,
    id: &str,
    title: &str,
    description: &str,
    meta: &str,
) {
    let [x, y, width, height] = rect;
    ui.fill(x, y + height, width + 118.0, 1.0, my3_border());
    let icon_y = y + (height - 44.0) * 0.5;
    let drawn = catalog
        .icons
        .get(id)
        .is_some_and(|(iw, ih, rgba)| ui.image(id, *iw, *ih, rgba, x + 4.0, icon_y, 44.0, 44.0));
    if !drawn {
        ui.rounded(x + 4.0, icon_y, 44.0, 44.0, 12.0, my3_accent_soft());
        ui.icon(fallback, x + 15.0, icon_y + 11.0, 22.0, my3_accent());
    }
    let text_w = width - 58.0;
    ui.text_clipped(
        Face::SemiBold,
        15.0,
        x + 58.0,
        y + 4.0,
        text_w,
        my3_text(),
        title,
    );
    ui.text_clipped(
        Face::Regular,
        12.5,
        x + 58.0,
        y + 25.0,
        text_w,
        my3_muted(),
        description,
    );
    ui.text_clipped(
        Face::Medium,
        11.5,
        x + 58.0,
        y + 44.0,
        text_w,
        my3_muted(),
        meta,
    );
}

impl Launcher {
    pub(super) fn draw_catalog(
        &mut self,
        ui: &mut Ui,
        content_x: f32,
        content_w: f32,
        h: f32,
        compact: bool,
        slide_y: f32,
    ) {
        let page = self.catalog.page;
        let header_y = 62.0 + slide_y;
        let source_w = (content_w * 0.56).min(214.0);
        let header_max = if page == Page::Shaders {
            content_w - source_w - 8.0
        } else {
            content_w
        };
        ui.text_clipped(
            Face::SemiBold,
            19.0,
            content_x,
            header_y,
            header_max,
            my3_text(),
            if page == Page::Mods {
                tr("Mods")
            } else if page == Page::Shaders && compact {
                tr("Shaders")
            } else if page == Page::Shaders {
                tr("Shader Packs")
            } else {
                tr("Resource Packs")
            },
        );
        // Starling: only shader packs have two sources; the Mods page lists the registry alone.
        if page == Page::Shaders {
            use crate::ha_launcher::shader_catalog::Origin;
            let sources = [Origin::Sunrise, Origin::Modrinth]
                .map(|origin| (origin.source().label(), Action::ShaderSource(origin)));
            let selected = usize::from(self.catalog.config.shader_source == Origin::Modrinth);
            segments(
                ui,
                &mut self.targets,
                [
                    content_x + content_w - source_w,
                    header_y - 3.0,
                    source_w,
                    34.0,
                ],
                &sources,
                selected,
                self.anim.tab(0, selected),
            );
        }

        // Search bar + Search button + Open folder / Import file pills
        let search_y = 98.0 + slide_y;
        let importing = page == Page::Mods && self.catalog.query.trim().starts_with("https://");
        let search_btn_w = if importing { 128.0 } else { 98.0 };
        let clear_w = if self.catalog.query.is_empty() {
            0.0
        } else {
            42.0
        };
        let field_w = content_w - search_btn_w - clear_w - 8.0;
        let search_hint = if page == Page::Mods {
            tr("Search mods or paste .smod HTTPS link...")
        } else {
            tr("Search catalog...")
        };
        let search_rect = ui.text_field(
            content_x,
            search_y,
            field_w,
            36.0,
            "",
            &self.catalog.query,
            search_hint,
            self.catalog.editing == Some("search"),
        );
        self.targets.push((search_rect, Action::Field("search")));
        if clear_w > 0.0 {
            icon_action_button(
                ui,
                &mut self.targets,
                [content_x + field_w + 6.0, search_y, 36.0, 36.0],
                my3_surface_high(),
                Icon::Close,
                Action::ClearSearch,
            );
        }

        button(
            ui,
            &mut self.targets,
            [
                content_x + field_w + clear_w + 8.0,
                search_y,
                search_btn_w,
                36.0,
            ],
            if importing {
                tr("Import .smod")
            } else {
                tr("Search")
            },
            Action::Search,
            true,
        );

        let kind = match page {
            Page::Mods => crate::ha_launcher::client::content_files::Kind::Mods,
            Page::Shaders => crate::ha_launcher::client::content_files::Kind::Shaders,
            _ => crate::ha_launcher::client::content_files::Kind::Packs,
        };
        let sub_y = 140.0 + slide_y;
        button(
            ui,
            &mut self.targets,
            [content_x, sub_y, 114.0, 32.0],
            tr("Open folder"),
            Action::OpenFolder(kind),
            false,
        );
        button(
            ui,
            &mut self.targets,
            [content_x + 122.0, sub_y, 114.0, 32.0],
            tr("Import file"),
            Action::Import(kind),
            false,
        );
        if !compact && !self.catalog.results.is_empty() {
            let status_line = self.error.as_deref().unwrap_or(&self.catalog.status);
            let fitted_status = ui.fit_text(
                Face::Regular,
                12.5,
                status_line,
                (content_w - 248.0).max(60.0),
            );
            ui.text(
                Face::Regular,
                12.5,
                content_x + 246.0,
                sub_y + 5.0,
                my3_muted(),
                &fitted_status,
            );
        }

        let bundled: Vec<_> = if page == Page::Mods && self.catalog.offset == 0 {
            let query = self.catalog.query.to_lowercase();
            crate::ha_launcher::client::mod_list::ANDROID_BUNDLED
                .into_iter()
                .filter(|(id, title, _)| {
                    id.contains(&query) || title.to_lowercase().contains(&query)
                })
                .collect()
        } else {
            Vec::new()
        };
        let catalog_rows: Vec<_> = self
            .catalog
            .results
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                !(page == Page::Mods
                    && p.source == crate::ha_launcher::browser::SourceId::Sunrise
                    && crate::ha_launcher::client::mod_list::ANDROID_BUNDLED
                        .iter()
                        .any(|(id, _, _)| *id == p.id))
            })
            .collect();
        let row_h = 68.0;
        let row_count = bundled.len() + catalog_rows.len();
        let top = 178.0 + slide_y;
        let bottom = h - 46.0;
        self.catalog.scroll = self
            .catalog
            .scroll
            .clamp(0.0, (row_count as f32 * row_h - (bottom - top)).max(0.0));
        self.list_view = Some([
            top,
            bottom,
            (row_count as f32 * row_h - (bottom - top)).max(0.0),
        ]);

        let fallback_icon = page_icon(page);
        ui.set_clip(Some([
            content_x - 2.0,
            top,
            content_w + 4.0,
            (bottom - top).max(1.0),
        ]));

        if row_count == 0 {
            let message = if self.catalog.searching() {
                tr("Searching…")
            } else if importing {
                tr("Press Import .smod to download this HTTPS link")
            } else if self.catalog.has_more {
                tr("No compatible items on this page")
            } else {
                tr("No results found")
            };
            let mid = (top + bottom) * 0.5;
            ui.icon(
                Icon::Search,
                content_x + content_w * 0.5 - 14.0,
                mid - 32.0,
                28.0,
                my3_muted(),
            );
            ui.centered_fit(
                Face::Medium,
                14.0,
                [content_x, mid + 2.0, content_w, 28.0],
                my3_text(),
                message,
            );
        }
        for (row, (id, title, description)) in bundled.iter().enumerate() {
            let y = top + row as f32 * row_h - self.catalog.scroll;
            let enabled = self.catalog.bundled_enabled.contains(*id);
            let (card, control) = row_rects(content_x, y, content_w);
            self.list_targets
                .push((card, Action::OpenBundledProject(id)));
            self.list_targets.push((control, Action::ToggleBundled(id)));
            let Some(hit) = ui.clip_rect(card) else {
                continue;
            };
            self.targets.push((hit, Action::OpenBundledProject(id)));
            project_row(
                ui,
                &self.catalog,
                card,
                fallback_icon,
                id,
                title,
                self.catalog
                    .enriched_summaries
                    .get(*id)
                    .map_or(*description, String::as_str),
                tr("Built-in"),
            );
            button(
                ui,
                &mut self.targets,
                control,
                if enabled { tr("Disable") } else { tr("Enable") },
                Action::ToggleBundled(id),
                !enabled,
            );
        }

        for (row, (i, p)) in catalog_rows.into_iter().enumerate() {
            let y = top + (row + bundled.len()) as f32 * row_h - self.catalog.scroll;
            let (card, control) = row_rects(content_x, y, content_w);
            let download = self.catalog.download_label(p);
            self.list_targets.push((card, Action::OpenProject(i)));
            if download.is_none() {
                self.list_targets.push((control, Action::Install(i)));
            }
            let Some(hit) = ui.clip_rect(card) else {
                continue;
            };
            self.targets.push((hit, Action::OpenProject(i)));
            let unsupported = crate::ha_launcher::catalog::native_unsupported(p);
            let summary = if unsupported {
                tr("Native .hnmod temporarily unsupported on Android; built-in mods are available.")
            } else {
                self.catalog
                    .enriched_summaries
                    .get(&p.id)
                    .map_or(p.summary.as_str(), String::as_str)
            };
            let meta = if p.downloads > 0 {
                trf(
                    "{source} · {downloads} downloads",
                    &[
                        ("source", p.source.label()),
                        ("downloads", &format_downloads(p.downloads)),
                    ],
                )
            } else {
                p.source.label().to_owned()
            };
            project_row(
                ui,
                &self.catalog,
                card,
                fallback_icon,
                &p.id,
                &p.title,
                summary,
                &meta,
            );
            if let Some(state) = download {
                // Unsupported projects still open their details. Only installed items get a check.
                if !unsupported && ui.measure(Face::Medium, 12.0, &state) + 32.0 <= control[2] {
                    ui.icon(
                        Icon::Check,
                        control[0] + 4.0,
                        control[1] + 11.0,
                        16.0,
                        my3_accent(),
                    );
                    ui.centered_fit(
                        Face::Medium,
                        12.0,
                        [control[0] + 20.0, control[1], control[2] - 20.0, control[3]],
                        my3_text(),
                        &state,
                    );
                } else {
                    ui.centered_fit(Face::Medium, 12.0, control, my3_muted(), &state);
                }
                if let Some(c) = ui.clip_rect(control) {
                    self.targets.push((c, Action::OpenProject(i)));
                }
            } else {
                button(
                    ui,
                    &mut self.targets,
                    control,
                    self.catalog.install_button(p),
                    Action::Install(i),
                    true,
                );
            }
        }
        ui.set_clip(None);
        let pager_y = h - 42.0;
        if self.catalog.offset > 0 {
            button(
                ui,
                &mut self.targets,
                [content_x, pager_y, 94.0, 34.0],
                tr("Previous"),
                Action::Previous,
                false,
            );
        }
        if self.catalog.has_more {
            button(
                ui,
                &mut self.targets,
                [content_x + content_w - 94.0, pager_y, 94.0, 34.0],
                tr("Next"),
                Action::Next,
                false,
            );
        }
        let page_number = (self.catalog.offset / PAGE_SIZE + 1).to_string();
        let caption = if self.catalog.offset > 0 || self.catalog.has_more {
            trf("Page {n}", &[("n", &page_number)])
        } else if compact && row_count > 0 {
            self.catalog.status.clone()
        } else {
            String::new()
        };
        let margin = if self.catalog.offset > 0 || self.catalog.has_more {
            98.0
        } else {
            0.0
        };
        ui.centered_fit(
            Face::Medium,
            12.0,
            [content_x + margin, pager_y, content_w - margin * 2.0, 34.0],
            my3_muted(),
            &caption,
        );
    }
}
