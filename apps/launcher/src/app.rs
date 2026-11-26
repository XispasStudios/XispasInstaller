//! Interfaz del launcher de Xispa Creative Suite.

use crate::catalog::{self, AppInfo, AppStatus, Category, Env, APPS};
use crate::{art, theme};
use eframe::egui::{self, vec2, Color32, RichText, Sense, Stroke};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Apps,
    Installed,
    About,
}

pub struct LauncherApp {
    env: Env,
    page: Page,
    query: String,
    category: Option<Category>,
    statuses: Vec<AppStatus>,
    last_scan: Instant,
    message: Option<(String, bool, Instant)>,
    confirm_uninstall: Option<usize>,
}

impl LauncherApp {
    pub fn new(ctx: &egui::Context, env: Env) -> Self {
        theme::apply(ctx);
        let mut app = Self {
            env,
            page: Page::Apps,
            query: String::new(),
            category: None,
            statuses: Vec::new(),
            last_scan: Instant::now(),
            message: None,
            confirm_uninstall: None,
        };
        app.rescan();
        app
    }

    fn rescan(&mut self) {
        self.statuses = APPS.iter().map(|a| self.env.status(a)).collect();
        self.last_scan = Instant::now();
    }

    fn notify(&mut self, text: impl Into<String>, ok: bool) {
        self.message = Some((text.into(), ok, Instant::now()));
    }

    fn index_of(app: &AppInfo) -> usize {
        APPS.iter().position(|a| a.id == app.id).unwrap_or(0)
    }

    fn do_install(&mut self, i: usize) {
        let app = APPS[i];
        match self.env.install(&app) {
            Ok(_) => self.notify(format!("{} instalado. Ya aparece en el menú de aplicaciones.", app.name), true),
            Err(e) => self.notify(e, false),
        }
        self.rescan();
    }

    fn do_uninstall(&mut self, i: usize) {
        let app = APPS[i];
        match self.env.uninstall(&app) {
            Ok(_) => self.notify(format!("{} desinstalado. Tus archivos no se han tocado.", app.name), true),
            Err(e) => self.notify(e, false),
        }
        self.rescan();
    }

    fn do_launch(&mut self, i: usize) {
        let app = APPS[i];
        match self.env.launch(&app) {
            Ok(()) => self.notify(format!("Abriendo {}…", app.name), true),
            Err(e) => self.notify(e, false),
        }
    }

    // ---------- paneles ----------

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
            art::paint_logo(ui.painter(), r);
            ui.vertical(|ui| {
                ui.label(RichText::new("Xispa").strong().size(17.0));
                ui.label(RichText::new("Creative Suite").color(theme::MUTED).size(12.5));
            });
        });
        ui.add_space(22.0);
        let installed = self.statuses.iter().filter(|s| matches!(s, AppStatus::Installed { .. })).count();
        for (page, label, badge) in [
            (Page::Apps, "Aplicaciones", APPS.len().to_string()),
            (Page::Installed, "Instaladas", installed.to_string()),
            (Page::About, "Acerca de", String::new()),
        ] {
            let selected = self.page == page;
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
            let fill = if selected {
                theme::ACCENT
            } else if resp.hovered() {
                theme::PANEL_LIGHT
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(r, 8.0, fill);
            ui.painter().text(r.left_center() + vec2(14.0, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(15.0), if selected { Color32::WHITE } else { theme::TEXT });
            if !badge.is_empty() {
                ui.painter().text(r.right_center() - vec2(14.0, 0.0), egui::Align2::RIGHT_CENTER, badge, egui::FontId::proportional(13.0), if selected { Color32::WHITE } else { theme::MUTED });
            }
            if resp.clicked() {
                self.page = page;
            }
            ui.add_space(2.0);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(12.0);
            ui.label(RichText::new(format!("Launcher {}", env!("CARGO_PKG_VERSION"))).small().color(theme::MUTED));
        });
    }

    fn header(&mut self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).size(26.0).strong());
                ui.label(RichText::new(subtitle).color(theme::MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::Frame::none().fill(theme::PANEL_LIGHT).rounding(8.0).inner_margin(egui::Margin::symmetric(10.0, 6.0)).show(ui, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Buscar aplicaciones").frame(false).desired_width(220.0));
                });
            });
        });
        ui.add_space(12.0);
    }

    fn category_chips(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let mut chip = |ui: &mut egui::Ui, label: &str, value: Option<Category>| {
                let selected = self.category == value;
                let b = egui::Button::new(RichText::new(label).color(if selected { Color32::WHITE } else { theme::TEXT }))
                    .fill(if selected { theme::ACCENT } else { theme::PANEL_LIGHT })
                    .rounding(16.0);
                if ui.add(b).clicked() {
                    self.category = value;
                }
            };
            chip(ui, "Todas", None);
            for c in Category::ALL {
                chip(ui, c.label(), Some(c));
            }
        });
        ui.add_space(14.0);
    }

    fn app_grid(&mut self, ui: &mut egui::Ui, only_installed: bool) {
        let list: Vec<&AppInfo> = catalog::filter(&self.query, self.category)
            .into_iter()
            .filter(|a| !only_installed || matches!(self.statuses[Self::index_of(a)], AppStatus::Installed { .. }))
            .collect();
        if list.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(if only_installed { "Todavía no hay aplicaciones instaladas." } else { "No hay aplicaciones que coincidan con la búsqueda." }).size(16.0));
                if only_installed && ui.button("Ver todas las aplicaciones").clicked() {
                    self.page = Page::Apps;
                }
            });
            return;
        }
        let gap = 14.0;
        let card_w = 300.0;
        let avail = ui.available_width() - 4.0;
        let cols = ((avail + gap) / (card_w + gap)).floor().max(1.0) as usize;
        let w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).floor();
        let mut action: Option<(usize, &'static str)> = None;
        for row in list.chunks(cols) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for app in row {
                    let i = Self::index_of(app);
                    let status = self.statuses[i];
                    ui.allocate_ui_with_layout(vec2(w, 190.0), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        if let Some(a) = self.card(ui, app, status, w) {
                            action = Some((i, a));
                        }
                    });
                }
            });
            ui.add_space(gap);
        }
        if let Some((i, a)) = action {
            match a {
                "abrir" => self.do_launch(i),
                "instalar" | "reinstalar" => self.do_install(i),
                "desinstalar" => self.confirm_uninstall = Some(i),
                _ => {}
            }
        }
    }

    /// Tarjeta de una aplicación. Devuelve la acción pulsada.
    fn card(&self, ui: &mut egui::Ui, app: &AppInfo, status: AppStatus, w: f32) -> Option<&'static str> {
        let mut action = None;
        let dev = status == AppStatus::InDevelopment;
        egui::Frame::none()
            .fill(theme::PANEL)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .rounding(14.0)
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.set_width(w - 34.0);
                ui.set_height(156.0);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
                    art::paint_app_icon(ui.painter(), r, app.id, app.hue, &app.initials(), dev);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("Xispa {}", app.name)).strong().size(16.0));
                        ui.label(RichText::new(app.category.label()).color(theme::MUTED).size(12.5));
                        let (text, col) = match status {
                            AppStatus::InDevelopment => ("En desarrollo", Color32::from_rgb(234, 179, 8)),
                            AppStatus::NotIncluded => ("No incluida en este paquete", theme::MUTED),
                            AppStatus::ReadyToInstall => ("Lista para instalar", theme::ACCENT_HOVER),
                            AppStatus::Installed { .. } => ("Instalada", Color32::from_rgb(34, 197, 94)),
                        };
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 4.0, col);
                            ui.label(RichText::new(text).color(col).size(12.5));
                        });
                    });
                });
                ui.add_space(8.0);
                ui.label(RichText::new(app.summary).color(if dev { theme::MUTED } else { theme::TEXT }));
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| match status {
                        AppStatus::Installed { can_reinstall } => {
                            if ui.add(egui::Button::new(RichText::new("Abrir").color(Color32::WHITE)).fill(theme::ACCENT).min_size(vec2(90.0, 30.0))).clicked() {
                                action = Some("abrir");
                            }
                            if can_reinstall && ui.button("Reinstalar").on_hover_text("Vuelve a instalar la versión incluida en este paquete").clicked() {
                                action = Some("reinstalar");
                            }
                            if ui.button("Desinstalar").clicked() {
                                action = Some("desinstalar");
                            }
                        }
                        AppStatus::ReadyToInstall => {
                            if ui.add(egui::Button::new(RichText::new("Instalar").color(Color32::WHITE)).fill(theme::ACCENT).min_size(vec2(90.0, 30.0))).clicked() {
                                action = Some("instalar");
                            }
                        }
                        AppStatus::NotIncluded => {
                            ui.add_enabled(false, egui::Button::new("Instalar").min_size(vec2(90.0, 30.0)))
                                .on_disabled_hover_text("Descarga el paquete completo de la suite para instalarla");
                        }
                        AppStatus::InDevelopment => {
                            ui.add_enabled(false, egui::Button::new("Próximamente").min_size(vec2(110.0, 30.0)));
                        }
                    });
                });
            });
        action
    }

    fn about(&mut self, ui: &mut egui::Ui) {
        ui.add_space(24.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
            art::paint_logo(ui.painter(), r);
            ui.vertical(|ui| {
                ui.label(RichText::new("Xispa Creative Suite").size(26.0).strong());
                ui.label(RichText::new(format!("Launcher {} · Xispa Studios", env!("CARGO_PKG_VERSION"))).color(theme::MUTED));
            });
        });
        ui.add_space(16.0);
        let available = APPS.iter().filter(|a| a.stage == catalog::Stage::Available).count();
        ui.label(format!("{available} de {} aplicaciones disponibles. El resto están en desarrollo.", APPS.len()));
        ui.label("Programas nativos para Linux escritos en Rust. Cada aplicación se instala por separado.");
        ui.add_space(12.0);
        ui.hyperlink_to("Web del proyecto", "https://claude.ai/artifact/X3pXgzopPHyEzTHDB3jWuv");
        ui.hyperlink_to("Código y versiones en GitHub", "https://github.com/XispasStudios/XispasInstaller");
        ui.add_space(16.0);
        ui.label(RichText::new("Dónde está cada cosa").strong());
        ui.label(RichText::new("Programas: ~/.local/bin   ·   Accesos del menú: ~/.local/share/applications").monospace().color(theme::MUTED));
        if let Some(dir) = &self.env.bundle_dir {
            ui.label(RichText::new(format!("Paquete de la suite: {}", dir.display())).monospace().color(theme::MUTED));
        }
    }

    pub fn frame(&mut self, ctx: &egui::Context) {
        // Detecta instalaciones hechas desde fuera (terminal, otra ventana).
        if self.last_scan.elapsed() > Duration::from_secs(3) {
            self.rescan();
        }
        ctx.request_repaint_after(Duration::from_secs(3));

        egui::SidePanel::left("menu").exact_width(220.0).resizable(false).show(ctx, |ui| self.sidebar(ui));
        if let Some((text, ok, at)) = self.message.clone() {
            if at.elapsed() < Duration::from_secs(6) {
                egui::TopBottomPanel::bottom("aviso").show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.label(RichText::new(text).color(if ok { Color32::from_rgb(134, 239, 172) } else { Color32::from_rgb(252, 165, 165) }));
                    ui.add_space(4.0);
                });
                ctx.request_repaint_after(Duration::from_millis(500));
            } else {
                self.message = None;
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG).inner_margin(egui::Margin::symmetric(26.0, 6.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.page {
                    Page::Apps => {
                        self.header(ui, "Aplicaciones", "Todas las herramientas de Xispa Creative Suite");
                        self.category_chips(ui);
                        self.app_grid(ui, false);
                    }
                    Page::Installed => {
                        self.header(ui, "Instaladas", "Las aplicaciones que ya tienes en este equipo");
                        self.app_grid(ui, true);
                    }
                    Page::About => self.about(ui),
                });
            });

        if let Some(i) = self.confirm_uninstall {
            let mut close = false;
            egui::Window::new("Desinstalar")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(format!("¿Quitar Xispa {} de este equipo?", APPS[i].name));
                    ui.label(RichText::new("Tus imágenes y proyectos no se borran.").color(theme::MUTED));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new("Desinstalar").color(Color32::WHITE)).fill(Color32::from_rgb(220, 38, 38))).clicked() {
                            self.do_uninstall(i);
                            close = true;
                        }
                        if ui.button("Cancelar").clicked() {
                            close = true;
                        }
                    });
                });
            if close {
                self.confirm_uninstall = None;
            }
        }
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Pos2, RawInput, Rect};

    #[test]
    fn renders_every_page_and_filters() {
        let ctx = egui::Context::default();
        let env = Env { home: Some(std::env::temp_dir().join("xispa-launcher-ui-test")), bundle_dir: None };
        let mut app = LauncherApp::new(&ctx, env);
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 760.0));
        let run = |app: &mut LauncherApp, events: Vec<Event>| {
            let input = RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| app.frame(ctx));
        };
        for page in [Page::Apps, Page::Installed, Page::About] {
            app.page = page;
            run(&mut app, vec![]);
        }
        app.page = Page::Apps;
        app.query = "foto".into();
        run(&mut app, vec![]);
        app.category = Some(Category::Cad3d);
        run(&mut app, vec![]);
        assert_eq!(app.statuses.len(), 15);
        assert_eq!(app.statuses[1], AppStatus::InDevelopment);
    }
}
