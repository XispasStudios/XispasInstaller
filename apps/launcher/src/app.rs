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

    // ---------- cabecera ----------

    /// Barra superior: insignia y nombre, pestañas en píldora y buscador.
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.add_space(20.0);
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            art::paint_logo(ui.painter(), r);
            ui.add_space(4.0);
            ui.label(theme::title("Xispa", 21.0).color(Color32::WHITE));
            ui.add_space(26.0);
            let installed = self.statuses.iter().filter(|s| matches!(s, AppStatus::Installed { .. })).count();
            for (page, label) in [
                (Page::Apps, format!("Aplicaciones · {}", APPS.len())),
                (Page::Installed, format!("Instaladas · {installed}")),
                (Page::About, "Acerca de".to_string()),
            ] {
                let selected = self.page == page;
                let b = egui::Button::new(theme::caps(&label, 13.0).color(if selected { Color32::WHITE } else { theme::MUTED }))
                    .fill(if selected { theme::PANEL_LIGHT } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .rounding(16.0)
                    .min_size(vec2(0.0, 32.0));
                if ui.add(b).clicked() {
                    self.page = page;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(20.0);
                let (r, _) = ui.allocate_exact_size(vec2(250.0, 36.0), Sense::hover());
                ui.painter().rect_filled(r, 18.0, theme::PANEL_LIGHT);
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(16.0, 9.0))));
                child.add(egui::TextEdit::singleline(&mut self.query).hint_text("Buscar aplicaciones").frame(false).desired_width(r.width() - 32.0));
            });
        });
    }

    fn hero(&mut self, ui: &mut egui::Ui) {
        ui.add_space(34.0);
        ui.label(theme::caps("Xispa Creative Suite", 12.5).color(theme::ACCENT_HOVER));
        ui.add_space(2.0);
        ui.label(theme::title("Crea a tu manera.", 46.0).color(Color32::WHITE));
        ui.add_space(4.0);
        ui.label(RichText::new("Programas nativos para Linux, sin suscripciones. Instala solo los que necesites.").color(theme::MUTED).size(16.0));
        ui.add_space(22.0);
    }

    fn category_chips(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let mut chip = |ui: &mut egui::Ui, label: &str, value: Option<Category>| {
                let b = if self.category == value { theme::primary_button(label) } else { theme::secondary_button(label) };
                if ui.add(b).clicked() {
                    self.category = value;
                }
            };
            chip(ui, "Todas", None);
            for c in Category::ALL {
                chip(ui, c.label(), Some(c));
            }
        });
        ui.add_space(20.0);
    }

    fn app_grid(&mut self, ui: &mut egui::Ui, only_installed: bool) {
        let list: Vec<&AppInfo> = catalog::filter(&self.query, self.category)
            .into_iter()
            .filter(|a| !only_installed || matches!(self.statuses[Self::index_of(a)], AppStatus::Installed { .. }))
            .collect();
        if list.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(theme::title(if only_installed { "Aún no hay nada instalado." } else { "Sin resultados." }, 22.0));
                ui.add_space(8.0);
                ui.label(RichText::new(if only_installed { "Instala una aplicación desde «Aplicaciones»." } else { "Prueba con otra búsqueda o categoría." }).color(theme::MUTED));
                ui.add_space(12.0);
                if only_installed && ui.add(theme::primary_button("Ver aplicaciones")).clicked() {
                    self.page = Page::Apps;
                }
            });
            return;
        }
        // Tarjetas redondeadas con separación entre ellas.
        let gap = 14.0;
        let avail = ui.available_width() - 2.0;
        let cols = ((avail + gap) / (290.0 + gap)).floor().clamp(1.0, 4.0) as usize;
        let w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).floor();
        let h = 204.0;
        let rows = list.len().div_ceil(cols);
        let (grid, _) = ui.allocate_exact_size(vec2(avail, rows as f32 * (h + gap) - gap), Sense::hover());
        let mut action: Option<(usize, &'static str)> = None;
        for (n, app) in list.iter().enumerate() {
            let (c, r) = (n % cols, n / cols);
            let cell = egui::Rect::from_min_size(grid.min + vec2(c as f32 * (w + gap), r as f32 * (h + gap)), vec2(w, h));
            let i = Self::index_of(app);
            let status = self.statuses[i];
            if let Some(a) = self.card(ui, cell, app, status) {
                action = Some((i, a));
            }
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

    /// Tarjeta de una aplicación en `cell`. Devuelve la acción pulsada.
    fn card(&self, ui: &mut egui::Ui, cell: egui::Rect, app: &AppInfo, status: AppStatus) -> Option<&'static str> {
        let p = ui.painter();
        let hovered = ui.rect_contains_pointer(cell);
        p.rect_filled(cell, 16.0, if hovered { theme::PANEL_LIGHT } else { theme::PANEL });
        p.rect_stroke(cell, 16.0, Stroke::new(1.0_f32, if hovered { theme::ACCENT.gamma_multiply(0.6) } else { theme::BORDER }));
        let dev = status == AppStatus::InDevelopment;
        let mut action = None;
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell.shrink(20.0)).layout(egui::Layout::top_down(egui::Align::LEFT)));
        let ui = &mut child;
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
            art::paint_app_icon(ui.painter(), r, app.id, app.hue, &app.initials(), dev);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(theme::title(&format!("Xispa {}", app.name), 17.0).color(if dev { theme::MUTED } else { Color32::WHITE }));
                ui.label(RichText::new(app.category.label()).color(theme::MUTED).size(13.0));
                let (text, col) = match status {
                    AppStatus::InDevelopment => ("En desarrollo", theme::WARN),
                    AppStatus::NotIncluded => ("No incluida", theme::MUTED),
                    AppStatus::ReadyToInstall => ("Lista para instalar", theme::ACCENT_HOVER),
                    AppStatus::Installed { .. } => ("Instalada", theme::OK),
                };
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.0, col);
                    ui.label(theme::caps(text, 11.5).color(col));
                });
            });
        });
        ui.add_space(10.0);
        ui.label(RichText::new(app.summary).color(if dev { theme::MUTED } else { theme::TEXT }));
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                match status {
                    AppStatus::Installed { can_reinstall } => {
                        if ui.add(theme::primary_button("Abrir")).clicked() {
                            action = Some("abrir");
                        }
                        if can_reinstall && ui.add(theme::secondary_button("Reinstalar")).on_hover_text("Vuelve a instalar la versión incluida en este paquete").clicked() {
                            action = Some("reinstalar");
                        }
                        if ui.add(theme::secondary_button("Desinstalar")).clicked() {
                            action = Some("desinstalar");
                        }
                    }
                    AppStatus::ReadyToInstall => {
                        if ui.add(theme::primary_button("Instalar")).clicked() {
                            action = Some("instalar");
                        }
                    }
                    AppStatus::NotIncluded => {
                        ui.add_enabled(false, theme::secondary_button("Instalar"))
                            .on_disabled_hover_text("Descarga el paquete completo de la suite para instalarla");
                    }
                    AppStatus::InDevelopment => {
                        ui.add_enabled(false, theme::secondary_button("Próximamente"));
                    }
                }
            });
        });
        action
    }

    fn about(&mut self, ui: &mut egui::Ui) {
        ui.add_space(30.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
            art::paint_logo(ui.painter(), r);
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.label(theme::title("Xispa Creative Suite", 30.0).color(Color32::WHITE));
                ui.label(theme::caps(&format!("Launcher {} · Xispa Studios", env!("CARGO_PKG_VERSION")), 11.0).color(theme::MUTED));
            });
        });
        ui.add_space(18.0);
        let available = APPS.iter().filter(|a| a.stage == catalog::Stage::Available).count();
        ui.label(format!("{available} de {} aplicaciones disponibles. El resto están en desarrollo.", APPS.len()));
        ui.label("Programas nativos para Linux escritos en Rust. Cada aplicación se instala por separado.");
        ui.add_space(14.0);
        ui.hyperlink_to(theme::caps("Web del proyecto", 12.0), "https://claude.ai/artifact/X3pXgzopPHyEzTHDB3jWuv");
        ui.hyperlink_to(theme::caps("Código en GitHub", 12.0), "https://github.com/XispasStudios/XispasInstaller");
        ui.add_space(18.0);
        ui.label(theme::caps("Dónde está cada cosa", 11.0).color(theme::MUTED));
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

        egui::TopBottomPanel::top("cabecera")
            .exact_height(64.0)
            .frame(egui::Frame::none().fill(theme::BG).stroke(Stroke::new(1.0_f32, theme::BORDER)))
            .show_separator_line(false)
            .show(ctx, |ui| self.top_bar(ui));
        if let Some((text, ok, at)) = self.message.clone() {
            if at.elapsed() < Duration::from_secs(6) {
                egui::TopBottomPanel::bottom("aviso").frame(egui::Frame::none().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(20.0, 10.0))).show(ctx, |ui| {
                    ui.label(theme::caps(&text, 11.5).color(if ok { theme::OK } else { Color32::from_rgb(252, 165, 165) }));
                });
                ctx.request_repaint_after(Duration::from_millis(500));
            } else {
                self.message = None;
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG).inner_margin(egui::Margin::symmetric(32.0, 0.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match self.page {
                        Page::Apps => {
                            self.hero(ui);
                            self.category_chips(ui);
                            self.app_grid(ui, false);
                        }
                        Page::Installed => {
                            ui.add_space(30.0);
                            ui.label(theme::title("Instaladas", 40.0).color(Color32::WHITE));
                            ui.label(RichText::new("Las aplicaciones que ya tienes en este equipo.").color(theme::MUTED));
                            ui.add_space(20.0);
                            self.app_grid(ui, true);
                        }
                        Page::About => self.about(ui),
                    }
                    ui.add_space(30.0);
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
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.add(theme::primary_button("Desinstalar")).clicked() {
                            self.do_uninstall(i);
                            close = true;
                        }
                        if ui.add(theme::secondary_button("Cancelar")).clicked() {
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
        assert_eq!(app.statuses[2], AppStatus::InDevelopment);
    }
}
