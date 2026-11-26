//! Interfaz de Kcodosz Hub.

use crate::data::{self, Settings, Snapshot};
use crate::roblox::{self, Client, Endpoints, Game};
use crate::{logo, theme};
use eframe::egui::{
    self, Color32, ColorImage, RichText, Sense, Stroke, TextureHandle, TextureOptions, vec2,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Home,
    Games,
    Community,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sort {
    Visits,
    Playing,
    Favorites,
    Updated,
    Name,
}

impl Sort {
    const ALL: [Sort; 5] = [
        Sort::Visits,
        Sort::Playing,
        Sort::Favorites,
        Sort::Updated,
        Sort::Name,
    ];
    fn label(self) -> &'static str {
        match self {
            Sort::Visits => "Más visitas",
            Sort::Playing => "Jugando ahora",
            Sort::Favorites => "Más favoritos",
            Sort::Updated => "Actualizados hace poco",
            Sort::Name => "Nombre",
        }
    }
}

enum Msg {
    Progress(String),
    Done(Box<Result<Snapshot, String>>),
}

pub struct HubApp {
    page: Page,
    settings: Settings,
    draft: Settings,
    snap: Option<Snapshot>,
    dir: PathBuf,
    endpoints: Endpoints,
    rx: Option<Receiver<Msg>>,
    progress: String,
    error: Option<String>,
    textures: HashMap<String, Option<TextureHandle>>,
    query: String,
    sort: Sort,
    only: u8,
    headless: bool,
    pub opened: Vec<String>,
}

/// Abre un enlace en el navegador del sistema.
fn open_url(url: &str) {
    let _ = std::process::Command::new("xdg-open")
        .arg(url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

impl HubApp {
    pub fn new(ctx: &egui::Context) -> Self {
        let dir = data::data_dir();
        let mut app = Self::with(ctx, dir, Endpoints::default());
        // Actualiza al abrir si no hay datos o tienen más de 10 minutos.
        if app
            .snap
            .as_ref()
            .is_none_or(|s| data::now().saturating_sub(s.fetched_at) > 600)
        {
            app.refresh(ctx);
        }
        app
    }

    fn with(ctx: &egui::Context, dir: PathBuf, endpoints: Endpoints) -> Self {
        theme::apply(ctx);
        let (settings, snap) = data::load(&dir);
        HubApp {
            page: Page::Home,
            draft: settings.clone(),
            settings,
            snap,
            dir,
            endpoints,
            rx: None,
            progress: String::new(),
            error: None,
            textures: HashMap::new(),
            query: String::new(),
            sort: Sort::Visits,
            only: 0,
            headless: false,
            opened: Vec::new(),
        }
    }

    #[cfg(test)]
    pub fn headless(ctx: &egui::Context, dir: PathBuf, endpoints: Endpoints) -> Self {
        let mut a = Self::with(ctx, dir, endpoints);
        a.headless = true;
        a
    }

    fn open(&mut self, url: String) {
        if !self.headless {
            open_url(&url);
        }
        self.opened.push(url);
    }

    pub fn loading(&self) -> bool {
        self.rx.is_some()
    }

    /// Descarga los datos en segundo plano.
    pub fn refresh(&mut self, ctx: &egui::Context) {
        if self.rx.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let (settings, dir, ep, ctx2) = (
            self.settings.clone(),
            self.dir.clone(),
            self.endpoints.clone(),
            ctx.clone(),
        );
        self.error = None;
        self.progress = "Conectando con Roblox…".into();
        std::thread::spawn(move || {
            let client = Client::new(ep);
            let tx2 = tx.clone();
            let c2 = ctx2.clone();
            let progress = move |m: &str| {
                let _ = tx2.send(Msg::Progress(m.to_string()));
                c2.request_repaint();
            };
            let r = data::fetch(&client, &settings, &dir, &progress);
            if let Ok(s) = &r {
                let _ = data::save(&dir, &settings, Some(s));
            }
            let _ = tx.send(Msg::Done(Box::new(r)));
            ctx2.request_repaint();
        });
        self.rx = Some(rx);
    }

    fn poll(&mut self) {
        let Some(rx) = &self.rx else { return };
        let mut done = None;
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Progress(p) => self.progress = p,
                Msg::Done(r) => done = Some(r),
            }
        }
        if let Some(r) = done {
            self.rx = None;
            match *r {
                Ok(s) => {
                    self.snap = Some(s);
                    self.textures.clear();
                }
                Err(e) => self.error = Some(e),
            }
        }
    }

    fn texture(&mut self, ctx: &egui::Context, key: &str) -> Option<TextureHandle> {
        if let Some(t) = self.textures.get(key) {
            return t.clone();
        }
        let path = self.snap.as_ref().and_then(|s| s.images.get(key)).cloned();
        let tex = path
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| image::load_from_memory(&b).ok())
            .map(|img| {
                let rgba = img.to_rgba8();
                let ci = ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                );
                ctx.load_texture(key, ci, TextureOptions::LINEAR)
            });
        self.textures.insert(key.to_string(), tex.clone());
        tex
    }

    // ---------- piezas ----------

    fn image_box(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        size: egui::Vec2,
        rounding: f32,
        fallback: &str,
    ) {
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        let ctx = ui.ctx().clone();
        match self.texture(&ctx, key) {
            Some(t) => {
                ui.painter().rect_filled(r, rounding, theme::PANEL_LIGHT);
                egui::Image::new(&t).rounding(rounding).paint_at(ui, r);
            }
            None => {
                ui.painter().rect_filled(r, rounding, theme::PANEL_LIGHT);
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    fallback,
                    theme::display(size.y * 0.4),
                    theme::MUTED,
                );
            }
        }
    }

    fn stat(ui: &mut egui::Ui, value: &str, label: &str, w: f32) {
        egui::Frame::none()
            .fill(theme::PANEL)
            .rounding(16.0)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.set_width(w - 32.0);
                ui.vertical(|ui| {
                    ui.label(theme::title(value, 28.0).color(Color32::WHITE));
                    ui.label(RichText::new(label).color(theme::MUTED));
                });
            });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.add_space(18.0);
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            logo::paint(ui.painter(), r);
            ui.label(theme::title("Kcodosz Hub", 20.0).color(Color32::WHITE));
            ui.add_space(22.0);
            for (p, label) in [
                (Page::Home, "Inicio"),
                (Page::Games, "Juegos"),
                (Page::Community, "Comunidad"),
                (Page::Settings, "Ajustes"),
            ] {
                let sel = self.page == p;
                let b = egui::Button::new(theme::caps(label, 13.0).color(if sel {
                    Color32::WHITE
                } else {
                    theme::MUTED
                }))
                .fill(if sel {
                    theme::PANEL_LIGHT
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(Stroke::NONE)
                .rounding(16.0)
                .min_size(vec2(0.0, 32.0));
                if ui.add(b).clicked() {
                    self.page = p;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(18.0);
                let busy = self.loading();
                if ui
                    .add_enabled(
                        !busy,
                        theme::primary_button(if busy {
                            "Actualizando…"
                        } else {
                            "Actualizar"
                        }),
                    )
                    .clicked()
                {
                    let ctx = ui.ctx().clone();
                    self.refresh(&ctx);
                }
                if busy {
                    ui.add(egui::Spinner::new());
                    ui.label(RichText::new(&self.progress).color(theme::MUTED));
                } else if let Some(s) = &self.snap {
                    ui.label(
                        RichText::new(format!(
                            "Actualizado {}",
                            data::ago(s.fetched_at, data::now())
                        ))
                        .color(theme::MUTED),
                    );
                }
            });
        });
    }

    fn empty_state(&mut self, ui: &mut egui::Ui) {
        ui.add_space(80.0);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(84.0, 84.0), Sense::hover());
            logo::paint(ui.painter(), r);
            ui.add_space(14.0);
            if self.loading() {
                ui.label(theme::title("Cargando tu mundo de Roblox…", 28.0));
                ui.add_space(8.0);
                ui.add(egui::Spinner::new().size(28.0));
                ui.label(RichText::new(&self.progress).color(theme::MUTED));
            } else {
                ui.label(theme::title("Aún no hay datos", 28.0));
                ui.label(
                    RichText::new(format!(
                        "Pulsa «Actualizar» para leer el perfil {} y la comunidad {} desde Roblox.",
                        self.settings.username, self.settings.group
                    ))
                    .color(theme::MUTED),
                );
                ui.add_space(10.0);
                if ui.add(theme::primary_button("Actualizar ahora")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.refresh(&ctx);
                }
            }
        });
    }

    fn error_banner(&mut self, ui: &mut egui::Ui) {
        let Some(e) = self.error.clone() else { return };
        ui.add_space(12.0);
        egui::Frame::none()
            .fill(Color32::from_rgb(60, 24, 20))
            .rounding(12.0)
            .inner_margin(14.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("No se ha podido actualizar: {e}"))
                            .color(Color32::from_rgb(252, 190, 170)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::secondary_button("Reintentar")).clicked() {
                            let ctx = ui.ctx().clone();
                            self.refresh(&ctx);
                        }
                    });
                });
                if self.snap.is_some() {
                    ui.label(
                        RichText::new("Mientras tanto se muestra la última copia guardada.")
                            .color(theme::MUTED),
                    );
                }
            });
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snap.clone() else { return };
        let p = &s.profile;
        ui.add_space(20.0);
        egui::Frame::none()
            .fill(theme::PANEL)
            .rounding(24.0)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(24.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    // Avatar de cuerpo entero sobre un fondo coral suave
                    let (r, _) = ui.allocate_exact_size(vec2(220.0, 220.0), Sense::hover());
                    ui.painter().rect_filled(r, 20.0, theme::HIGHLIGHT);
                    let ctx = ui.ctx().clone();
                    if let Some(t) = self.texture(&ctx, "avatar") {
                        egui::Image::new(&t).paint_at(ui, r.shrink(6.0));
                    } else {
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            "K",
                            theme::display(90.0),
                            theme::ACCENT_HOVER,
                        );
                    }
                    ui.add_space(20.0);
                    ui.vertical(|ui| {
                        ui.label(theme::caps("Perfil de Roblox", 12.5).color(theme::ACCENT_HOVER));
                        ui.horizontal(|ui| {
                            ui.label(
                                theme::title(
                                    if p.display_name.is_empty() {
                                        &p.name
                                    } else {
                                        &p.display_name
                                    },
                                    44.0,
                                )
                                .color(Color32::WHITE),
                            );
                            if p.verified {
                                ui.label(
                                    RichText::new("✔")
                                        .color(Color32::from_rgb(96, 165, 250))
                                        .size(22.0),
                                )
                                .on_hover_text("Verificado");
                            }
                        });
                        ui.label(
                            RichText::new(format!(
                                "@{}  ·  En Roblox desde el {}",
                                p.name,
                                data::date(&p.created)
                            ))
                            .color(theme::MUTED)
                            .size(15.0),
                        );
                        ui.add_space(8.0);
                        if !p.description.trim().is_empty() {
                            ui.label(RichText::new(p.description.trim()).size(15.0));
                            ui.add_space(8.0);
                        }
                        ui.horizontal(|ui| {
                            for (v, l) in [
                                (s.followers, "seguidores"),
                                (s.friends, "amigos"),
                                (s.following, "siguiendo"),
                            ] {
                                if let Some(v) = v {
                                    ui.label(
                                        theme::title(&data::short(v), 20.0).color(Color32::WHITE),
                                    );
                                    ui.label(RichText::new(l).color(theme::MUTED));
                                    ui.add_space(14.0);
                                }
                            }
                        });
                        ui.add_space(10.0);
                        if ui
                            .add(theme::primary_button("Ver perfil en Roblox"))
                            .clicked()
                        {
                            self.open(roblox::profile_url(p.id));
                        }
                    });
                });
            });

        ui.add_space(16.0);
        let gap = 12.0;
        let w = ((ui.available_width() - gap * 3.0) / 4.0).floor();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            Self::stat(ui, &s.games.len().to_string(), "juegos creados", w);
            Self::stat(ui, &data::short(s.total_visits()), "visitas en total", w);
            Self::stat(ui, &data::short(s.playing_now()), "jugando ahora", w);
            Self::stat(ui, &data::short(s.total_favorites()), "favoritos", w);
        });

        if let Some(g) = s.group.clone() {
            ui.add_space(16.0);
            egui::Frame::none()
                .fill(theme::PANEL)
                .rounding(20.0)
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .inner_margin(18.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        self.image_box(ui, "grupo", vec2(72.0, 72.0), 16.0, "K");
                        ui.add_space(8.0);
                        ui.vertical(|ui| {
                            ui.label(theme::caps("Comunidad", 12.0).color(theme::ACCENT_HOVER));
                            ui.label(theme::title(&g.name, 24.0).color(Color32::WHITE));
                            ui.label(
                                RichText::new(format!("{} miembros", data::short(g.member_count)))
                                    .color(theme::MUTED),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(theme::secondary_button("Ver comunidad")).clicked() {
                                self.page = Page::Community;
                            }
                        });
                    });
                });
        }

        ui.add_space(20.0);
        ui.label(theme::title("Los más jugados", 24.0).color(Color32::WHITE));
        ui.add_space(8.0);
        let mut top = s.games.clone();
        top.sort_by_key(|g| std::cmp::Reverse(g.visits));
        top.truncate(3);
        if top.is_empty() {
            ui.label(RichText::new("No se han encontrado juegos públicos.").color(theme::MUTED));
        } else {
            self.game_grid(ui, &top);
        }
        if !s.warnings.is_empty() {
            ui.add_space(14.0);
            for w in &s.warnings {
                ui.label(RichText::new(format!("Aviso: {w}")).color(theme::WARN));
            }
        }
    }

    fn game_card(&mut self, ui: &mut egui::Ui, g: &Game, w: f32) {
        egui::Frame::none()
            .fill(theme::PANEL)
            .rounding(18.0)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(14.0)
            .show(ui, |ui| {
                ui.set_width(w - 28.0);
                ui.vertical(|ui| {
                    let side = w - 28.0;
                    self.image_box(
                        ui,
                        &format!("juego-{}", g.id),
                        vec2(side, side * 0.56),
                        12.0,
                        "🎮",
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(theme::title(&g.name, 17.0).color(Color32::WHITE));
                    });
                    ui.horizontal(|ui| {
                        let tag = if g.source == "Tú" {
                            "Tuyo".to_string()
                        } else {
                            format!("Comunidad · {}", g.source)
                        };
                        ui.label(RichText::new(tag).color(theme::ACCENT_HOVER).size(12.5));
                        if !g.genre.is_empty() && g.genre != "All" {
                            ui.label(
                                RichText::new(format!("· {}", g.genre))
                                    .color(theme::MUTED)
                                    .size(12.5),
                            );
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if g.playing > 0 {
                            let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 4.0, theme::OK);
                        }
                        ui.label(
                            RichText::new(format!("{} jugando", data::short(g.playing))).color(
                                if g.playing > 0 {
                                    theme::OK
                                } else {
                                    theme::MUTED
                                },
                            ),
                        );
                        ui.label(
                            RichText::new(format!(
                                "· {} visitas · {} favoritos",
                                data::short(g.visits),
                                data::short(g.favorites)
                            ))
                            .color(theme::MUTED),
                        );
                    });
                    ui.label(
                        RichText::new(format!("Actualizado el {}", data::date(&g.updated)))
                            .color(theme::MUTED)
                            .size(12.5),
                    );
                    if !g.description.trim().is_empty() {
                        let mut d: String = g.description.trim().chars().take(110).collect();
                        if g.description.trim().chars().count() > 110 {
                            d.push('…');
                        }
                        ui.label(RichText::new(d).size(13.5))
                            .on_hover_text(g.description.trim());
                    }
                    ui.add_space(6.0);
                    if ui.add(theme::primary_button("Jugar en Roblox")).clicked() {
                        self.open(g.url());
                    }
                });
            });
    }

    fn game_grid(&mut self, ui: &mut egui::Ui, games: &[Game]) {
        let gap = 14.0;
        let avail = ui.available_width();
        let cols = ((avail + gap) / (300.0 + gap)).floor().clamp(1.0, 4.0) as usize;
        let w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).floor() - 2.0;
        for row in games.chunks(cols) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for g in row {
                    self.game_card(ui, g, w);
                }
            });
            ui.add_space(gap);
        }
    }

    fn games_page(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snap.clone() else { return };
        ui.add_space(20.0);
        ui.label(theme::title("Juegos", 40.0).color(Color32::WHITE));
        ui.label(
            RichText::new(format!(
                "{} juegos públicos tuyos y de tu comunidad",
                s.games.len()
            ))
            .color(theme::MUTED),
        );
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(260.0, 34.0), Sense::hover());
            ui.painter().rect_filled(r, 17.0, theme::PANEL_LIGHT);
            let mut child =
                ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(14.0, 8.0))));
            child.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Buscar juego")
                    .frame(false)
                    .desired_width(r.width() - 28.0),
            );
            ui.add_space(10.0);
            egui::ComboBox::from_id_salt("orden")
                .selected_text(self.sort.label())
                .show_ui(ui, |ui| {
                    for o in Sort::ALL {
                        ui.selectable_value(&mut self.sort, o, o.label());
                    }
                });
            ui.add_space(10.0);
            for (v, l) in [(0u8, "Todos"), (1, "Tuyos"), (2, "De la comunidad")] {
                let b = if self.only == v {
                    theme::primary_button(l)
                } else {
                    theme::secondary_button(l)
                };
                if ui.add(b).clicked() {
                    self.only = v;
                }
            }
        });
        ui.add_space(14.0);
        let q = self.query.trim().to_lowercase();
        let mut list: Vec<Game> = s
            .games
            .iter()
            .filter(|g| {
                q.is_empty()
                    || g.name.to_lowercase().contains(&q)
                    || g.description.to_lowercase().contains(&q)
            })
            .filter(|g| match self.only {
                1 => g.source == "Tú",
                2 => g.source != "Tú",
                _ => true,
            })
            .cloned()
            .collect();
        match self.sort {
            Sort::Visits => list.sort_by_key(|g| std::cmp::Reverse(g.visits)),
            Sort::Playing => list.sort_by_key(|g| std::cmp::Reverse(g.playing)),
            Sort::Favorites => list.sort_by_key(|g| std::cmp::Reverse(g.favorites)),
            Sort::Updated => list.sort_by(|a, b| b.updated.cmp(&a.updated)),
            Sort::Name => list.sort_by_key(|g| g.name.to_lowercase()),
        }
        if list.is_empty() {
            ui.label(RichText::new("No hay juegos que coincidan.").color(theme::MUTED));
        } else {
            self.game_grid(ui, &list);
        }
    }

    fn community(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.snap.clone() else { return };
        ui.add_space(20.0);
        let Some(g) = s.group.clone() else {
            ui.label(theme::title("Comunidad", 40.0));
            ui.label(
                RichText::new(format!(
                    "No se ha encontrado la comunidad «{}». Revisa el nombre en Ajustes.",
                    self.settings.group
                ))
                .color(theme::MUTED),
            );
            return;
        };
        egui::Frame::none()
            .fill(theme::PANEL)
            .rounding(24.0)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(24.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    self.image_box(ui, "grupo", vec2(150.0, 150.0), 24.0, "K");
                    ui.add_space(18.0);
                    ui.vertical(|ui| {
                        ui.label(
                            theme::caps("Comunidad de Roblox", 12.5).color(theme::ACCENT_HOVER),
                        );
                        ui.label(theme::title(&g.name, 44.0).color(Color32::WHITE));
                        let mut info = format!("{} miembros", data::short(g.member_count));
                        if let Some(o) = &g.owner {
                            info += &format!("  ·  Dueño: @{}", o.username);
                        }
                        info += if g.public_entry {
                            "  ·  Entrada libre"
                        } else {
                            "  ·  Con aprobación"
                        };
                        ui.label(RichText::new(info).color(theme::MUTED).size(15.0));
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(theme::primary_button(if g.public_entry {
                                    "Unirse en Roblox"
                                } else {
                                    "Solicitar unirse"
                                }))
                                .clicked()
                            {
                                self.open(roblox::group_url(g.id));
                            }
                        });
                    });
                });
            });
        if let Some(sh) = g.shout.as_ref().filter(|s| !s.body.trim().is_empty()) {
            ui.add_space(14.0);
            egui::Frame::none()
                .fill(theme::HIGHLIGHT)
                .rounding(18.0)
                .inner_margin(18.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        theme::caps(
                            &format!("Último anuncio · {}", data::date(&sh.updated)),
                            12.5,
                        )
                        .color(theme::ACCENT_HOVER),
                    );
                    ui.label(
                        RichText::new(sh.body.trim())
                            .size(16.0)
                            .color(Color32::WHITE),
                    );
                });
        }
        if !g.description.trim().is_empty() {
            ui.add_space(14.0);
            ui.label(theme::title("Sobre la comunidad", 22.0).color(Color32::WHITE));
            ui.label(RichText::new(g.description.trim()).size(15.0));
        }
        let games: Vec<Game> = s
            .games
            .iter()
            .filter(|x| x.source != "Tú")
            .cloned()
            .collect();
        if !games.is_empty() {
            ui.add_space(18.0);
            ui.label(theme::title("Juegos de la comunidad", 22.0).color(Color32::WHITE));
            ui.add_space(8.0);
            self.game_grid(ui, &games);
        }
    }

    fn settings_page(&mut self, ui: &mut egui::Ui) {
        ui.add_space(20.0);
        ui.label(theme::title("Ajustes", 40.0).color(Color32::WHITE));
        ui.add_space(10.0);
        egui::Frame::none()
            .fill(theme::PANEL)
            .rounding(20.0)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(20.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width().min(620.0));
                egui::Grid::new("ajustes")
                    .num_columns(2)
                    .spacing(vec2(14.0, 12.0))
                    .show(ui, |ui| {
                        ui.label("Usuario de Roblox");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.username)
                                .desired_width(260.0),
                        );
                        ui.end_row();
                        ui.label("Comunidad");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft.group).desired_width(260.0),
                        );
                        ui.end_row();
                    });
                ui.add_space(10.0);
                let valid = !self.draft.username.trim().is_empty();
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            valid && !self.loading(),
                            theme::primary_button("Guardar y actualizar"),
                        )
                        .clicked()
                    {
                        self.settings = Settings {
                            username: self.draft.username.trim().into(),
                            group: self.draft.group.trim().into(),
                        };
                        let _ = data::save(&self.dir, &self.settings, None);
                        let ctx = ui.ctx().clone();
                        self.refresh(&ctx);
                        self.page = Page::Home;
                    }
                    if ui.add(theme::secondary_button("Restablecer")).clicked() {
                        self.draft = Settings::default();
                    }
                });
            });
        ui.add_space(16.0);
        ui.label(RichText::new("Los datos se leen de la API pública de Roblox (sin iniciar sesión ni contraseñas) y se guardan en:").color(theme::MUTED));
        ui.label(
            RichText::new(self.dir.display().to_string())
                .monospace()
                .color(theme::MUTED),
        );
        ui.label(
            RichText::new(format!("Kcodosz Hub {}", env!("CARGO_PKG_VERSION"))).color(theme::MUTED),
        );
    }

    pub fn frame(&mut self, ctx: &egui::Context) {
        self.poll();
        egui::TopBottomPanel::top("barra")
            .exact_height(64.0)
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER)),
            )
            .show(ctx, |ui| self.top_bar(ui));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(28.0, 0.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.error_banner(ui);
                        if self.page == Page::Settings {
                            self.settings_page(ui);
                        } else if self.snap.is_none() {
                            self.empty_state(ui);
                        } else {
                            match self.page {
                                Page::Home => self.home(ui),
                                Page::Games => self.games_page(ui),
                                Page::Community => self.community(ui),
                                Page::Settings => {}
                            }
                        }
                        ui.add_space(30.0);
                    });
            });
    }
}

impl eframe::App for HubApp {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.frame(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, RawInput, Rect};

    fn run(ctx: &egui::Context, app: &mut HubApp) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 820.0))),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.frame(ctx));
    }

    #[test]
    fn loads_from_roblox_and_shows_every_page() {
        let m = crate::mock::start(true);
        let dir = std::env::temp_dir().join(format!("kcodosz-hub-ui-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ctx = egui::Context::default();
        let mut app = HubApp::headless(&ctx, dir.clone(), crate::mock::endpoints(&m));
        run(&ctx, &mut app);
        app.refresh(&ctx);
        for _ in 0..200 {
            run(&ctx, &mut app);
            if !app.loading() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(!app.loading(), "la descarga termina");
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(app.snap.as_ref().unwrap().games.len(), 2);
        for page in [Page::Home, Page::Games, Page::Community, Page::Settings] {
            app.page = page;
            for sort in Sort::ALL {
                app.sort = sort;
                run(&ctx, &mut app);
            }
        }
        assert!(
            app.textures.values().any(|t| t.is_some()),
            "se cargan las imágenes"
        );
        // Al volver a abrir, los datos están guardados para verlos sin conexión.
        let again = HubApp::headless(&ctx, dir.clone(), crate::mock::endpoints(&m));
        assert_eq!(again.snap.unwrap().profile.name, "SecretKcodosz");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn shows_error_without_connection() {
        let dir = std::env::temp_dir().join(format!("kcodosz-hub-ui-err-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ctx = egui::Context::default();
        let dead = Endpoints {
            users: "http://127.0.0.1:9".into(),
            friends: "http://127.0.0.1:9".into(),
            groups: "http://127.0.0.1:9".into(),
            games: "http://127.0.0.1:9".into(),
            thumbnails: "http://127.0.0.1:9".into(),
        };
        let mut app = HubApp::headless(&ctx, dir.clone(), dead);
        app.refresh(&ctx);
        for _ in 0..300 {
            run(&ctx, &mut app);
            if !app.loading() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(app.error.is_some());
        run(&ctx, &mut app);
        let _ = std::fs::remove_dir_all(dir);
    }
}
