//! Spike de interfaz: eframe/egui 0.38 + modern-egui 0.3 + CEF OSR (windowless).
//!
//! - La barra/pestañas se dibujan con egui (look oscuro moderno tipo OpenCode/ytm-rs).
//! - El contenido web llega por `RenderHandler::on_paint` (BGRA -> textura egui) y el
//!   ratón/rueda/teclado/foco de egui se reenvían a `BrowserHost`.
//! - Pensado para medir RAM/CPU frente a CEF Views; no es aún el navegador completo.

mod osr;
mod youtube;

use std::time::Duration;

use cef::*;
use eframe::egui;
use egui_phosphor::regular as ph;
use modern_egui::theme;

const BG: [f32; 4] = [0.039, 0.043, 0.063, 1.0];

fn main() -> Result<(), &'static str> {
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    let args = args::Args::new();
    let Some(_cmd_line) = args.as_cmd_line() else {
        return Err("no se pudieron leer los argumentos de línea de comandos");
    };
    let mut app = osr::SpikeApp::new();
    let ret = execute_process(
        Some(args.as_main_args()),
        Some(&mut app),
        std::ptr::null_mut(),
    );
    if ret >= 0 {
        return Ok(());
    }

    let debug_port = std::env::var("JUPITER_CDP_PORT")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(9222);
    let shared = osr::new_shared();

    let settings = Settings {
        no_sandbox: 1,
        multi_threaded_message_loop: 1,
        windowless_rendering_enabled: 1,
        remote_debugging_port: debug_port,
        ..Default::default()
    };
    if initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    ) != 1
    {
        return Err("CefInitialize falló");
    }

    let start_url = std::env::var("JUPITER_START_URL")
        .unwrap_or_else(|_| "https://example.org/".to_string());
    let app_shared = shared.clone();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 780.0])
            .with_min_inner_size([960.0, 600.0])
            .with_title("Jupiter Rust · spike egui + CEF OSR"),
        renderer: eframe::Renderer::Glow,
        centered: true,
        ..Default::default()
    };
    let result = eframe::run_native(
        "Jupiter Rust · spike egui + CEF OSR",
        options,
        Box::new(move |cc| Ok(Box::new(JupiterEguiApp::new(cc, app_shared, start_url)))),
    );

    osr::close_browser(&shared);
    std::thread::sleep(Duration::from_millis(700));
    shutdown();
    result.map_err(|_| "eframe falló")
}

struct JupiterEguiApp {
    shared: osr::Shared,
    tex: Option<egui::TextureHandle>,
    last_seq: u64,
    address: String,
    address_has_focus: bool,
    address_dirty: bool,
    address_id: Option<egui::Id>,
    last_url: String,
    web_focused: bool,
    pointer_was_in_web: bool,
    web_rect: egui::Rect,
    last_mouse: (i32, i32),
    last_sent_resize: (i32, i32, i32),
    last_key_vk: i32,
}

impl JupiterEguiApp {
    fn new(cc: &eframe::CreationContext<'_>, shared: osr::Shared, start_url: String) -> Self {
        // Tema oscuro con acento violeta (Jupiter / OpenCode / ytm-rs).
        let dark = theme::Palette {
            bg: egui::Color32::from_rgb(10, 11, 16),
            surface: egui::Color32::from_rgb(17, 19, 27),
            surface_alt: egui::Color32::from_rgb(25, 29, 40),
            elevated: egui::Color32::from_rgb(30, 34, 47),
            border: egui::Color32::from_rgb(43, 48, 64),
            border_strong: egui::Color32::from_rgb(76, 84, 110),
            text: egui::Color32::from_rgb(232, 235, 245),
            text_strong: egui::Color32::from_rgb(250, 251, 255),
            text_muted: egui::Color32::from_rgb(142, 150, 172),
            accent: egui::Color32::from_rgb(124, 108, 255),
            accent_hover: egui::Color32::from_rgb(154, 143, 255),
            accent_active: egui::Color32::from_rgb(100, 84, 230),
            on_accent: egui::Color32::from_rgb(12, 13, 20),
            ..theme::Palette::dark()
        };
        theme::apply_with(&cc.egui_ctx, dark, theme::Palette::light());
        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);

        let mut fonts = egui::FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        cc.egui_ctx.set_fonts(fonts);

        {
            let mut s = shared.lock().unwrap();
            s.ctx = Some(cc.egui_ctx.clone());
            s.scale = cc.egui_ctx.pixels_per_point();
            s.view_w = 1240;
            s.view_h = 700;
        }
        let parent = osr::parent_handle(cc);
        osr::create_browser(&shared, parent, &start_url);

        Self {
            shared,
            tex: None,
            last_seq: 0,
            address: start_url.clone(),
            address_has_focus: false,
            address_dirty: false,
            address_id: None,
            last_url: start_url,
            web_focused: false,
            pointer_was_in_web: false,
            web_rect: egui::Rect::NOTHING,
            last_mouse: (0, 0),
            last_sent_resize: (0, 0, 0),
            last_key_vk: 0,
        }
    }

    fn navigate_from_address(&mut self) {
        let text = self.address.trim().to_string();
        if text.is_empty() {
            return;
        }
        let url = if text.starts_with("http://")
            || text.starts_with("https://")
            || text.starts_with("file://")
            || text.starts_with("data:")
            || text.starts_with("about:")
        {
            text
        } else if text.contains('.') && !text.contains(' ') {
            format!("https://{text}")
        } else {
            let q = text.replace(' ', "+");
            format!("https://www.google.com/search?q={q}")
        };
        osr::navigate(&self.shared, &url);
        self.address_dirty = false;
        self.web_focused = true;
        osr::set_focus(&self.shared, true);
    }

    fn chrome(&mut self, ui: &mut egui::Ui) {
        let p = theme::Palette::of(ui.ctx());
        egui::Frame::new()
            .fill(p.surface)
            .inner_margin(egui::Margin::symmetric(14, 8))
            .show(ui, |ui| {
                // Fila de pestañas / chips.
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(p.surface_alt)
                        .stroke(egui::Stroke::new(1.0, p.border))
                        .corner_radius(egui::CornerRadius::same(11))
                        .inner_margin(egui::Margin::symmetric(11, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(ph::PLANET)
                                        .size(13.0)
                                        .color(egui::Color32::from_rgb(255, 183, 108)),
                                );
                                let title = {
                                    let s = self.shared.lock().unwrap();
                                    let t = s.title.trim();
                                    if t.is_empty() {
                                        "Nueva pestaña".to_string()
                                    } else {
                                        let mut t = t.to_string();
                                        if t.chars().count() > 34 {
                                            t = t.chars().take(32).collect::<String>() + "…";
                                        }
                                        t
                                    }
                                };
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(title)
                                            .size(12.5)
                                            .color(p.text_strong),
                                    )
                                    .selectable(false),
                                );
                                ui.label(
                                    egui::RichText::new(ph::X)
                                        .size(11.0)
                                        .color(p.text_muted),
                                );
                            });
                        });

                    if ui
                        .add(
                            theme::StyledButton::ghost(
                                egui::RichText::new(ph::PLUS).size(13.0),
                            )
                            .small(),
                        )
                        .on_hover_text("Nueva pestaña")
                        .clicked()
                    {
                        osr::navigate(&self.shared, "https://example.org/");
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgba_unmultiplied(124, 108, 255, 24))
                            .stroke(egui::Stroke::new(
                                1.0,
                                egui::Color32::from_rgba_unmultiplied(124, 108, 255, 90),
                            ))
                            .corner_radius(egui::CornerRadius::same(20))
                            .inner_margin(egui::Margin::symmetric(10, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(format!("{} egui 0.38 · CEF OSR", ph::SPARKLE))
                                        .size(10.5)
                                        .color(egui::Color32::from_rgb(177, 168, 255)),
                                );
                            });
                        let loading = self.shared.lock().unwrap().loading;
                        let status = if loading { "Cargando" } else { "Listo" };
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {status}",
                                if loading { ph::SPINNER } else { ph::CIRCLE }
                            ))
                            .size(10.5)
                            .color(if loading { p.warning } else { p.success }),
                        );
                    });
                });

                ui.add_space(6.0);

                // Barra de navegación + dirección + acciones.
                ui.horizontal(|ui| {
                    if ui
                        .add(theme::StyledButton::ghost(ph::ARROW_LEFT))
                        .on_hover_text("Atrás")
                        .clicked()
                    {
                        osr::go_back(&self.shared);
                    }
                    if ui
                        .add(theme::StyledButton::ghost(ph::ARROW_RIGHT))
                        .on_hover_text("Adelante")
                        .clicked()
                    {
                        osr::go_forward(&self.shared);
                    }
                    if ui
                        .add(theme::StyledButton::ghost(ph::ARROW_CLOCKWISE))
                        .on_hover_text("Recargar")
                        .clicked()
                    {
                        osr::reload(&self.shared);
                    }
                    if ui
                        .add(theme::StyledButton::ghost(ph::HOUSE))
                        .on_hover_text("Inicio")
                        .clicked()
                    {
                        osr::navigate(&self.shared, "https://example.org/");
                    }

                    ui.add_space(4.0);
                    let right_reserve = 235.0;
                    let addr_w = (ui.available_width() - right_reserve).max(180.0);
                    let resp = egui::Frame::new()
                        .fill(p.surface_alt)
                        .stroke(egui::Stroke::new(
                            1.0,
                            if self.address_has_focus {
                                p.accent
                            } else {
                                p.border
                            },
                        ))
                        .corner_radius(egui::CornerRadius::same(11))
                        .inner_margin(egui::Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let icon = if self.address.starts_with("https://") {
                                    ph::LOCK_SIMPLE
                                } else {
                                    ph::GLOBE
                                };
                                ui.label(
                                    egui::RichText::new(icon)
                                        .size(12.0)
                                        .color(if self.address.starts_with("https://") {
                                            p.success
                                        } else {
                                            p.text_muted
                                        }),
                                );
                                ui.add_sized(
                                    [(addr_w - 42.0).max(100.0), 22.0],
                                    egui::TextEdit::singleline(&mut self.address)
                                        .frame(egui::Frame::NONE)
                                        .font(egui::FontId::proportional(13.0))
                                        .hint_text("Busca en la web o escribe una dirección")
                                        .margin(egui::Margin::symmetric(4, 2)),
                                )
                            })
                            .inner
                        })
                        .inner;
                    self.address_id = Some(resp.id);
                    if resp.changed() {
                        self.address_dirty = true;
                    }
                    let focused = resp.has_focus();
                    if focused && self.web_focused {
                        self.web_focused = false;
                        osr::set_focus(&self.shared, false);
                    }
                    if resp.gained_focus() {
                        self.address_has_focus = true;
                    } else if resp.lost_focus() {
                        self.address_has_focus = false;
                    }
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.navigate_from_address();
                    }

                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(p.surface_alt)
                        .stroke(egui::Stroke::new(1.0, p.border))
                        .corner_radius(egui::CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(9, 5))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(format!("{} Escudos", ph::SHIELD_CHECK))
                                    .size(11.5)
                                    .color(p.success),
                            );
                        });
                    if ui
                        .add(theme::StyledButton::ghost(ph::GEAR))
                        .on_hover_text("Ajustes")
                        .clicked()
                    {}
                    if ui
                        .add(theme::StyledButton::ghost(ph::USER_CIRCLE))
                        .on_hover_text("Perfil")
                        .clicked()
                    {}
                });

                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("BARRA DE MARCADORES")
                            .size(9.5)
                            .color(p.text_muted),
                    );
                    for (label, url) in [
                        ("YouTube", "https://www.youtube.com/"),
                        ("GitHub", "https://github.com/"),
                        ("Wikipedia", "https://www.wikipedia.org/"),
                        ("MDN", "https://developer.mozilla.org/"),
                    ] {
                        if ui
                            .add(
                                theme::StyledButton::ghost(format!("{} {label}", ph::STAR))
                                    .small(),
                            )
                            .clicked()
                        {
                            osr::navigate(&self.shared, url);
                        }
                    }
                });
            });
        // Línea inferior sutil del chrome.
        let rect = ui.min_rect();
        ui.painter().hline(
            rect.x_range(),
            rect.bottom(),
            egui::Stroke::new(1.0, p.border),
        );
    }

    fn web_view(&mut self, ui: &mut egui::Ui) {
        let p = theme::Palette::of(ui.ctx());
        let avail = ui.available_rect_before_wrap();
        let (rect, _response) =
            ui.allocate_exact_size(avail.size(), egui::Sense::click_and_drag());
        self.web_rect = rect;

        // Avisar a CEF del tamaño (en DIP) y escala de la pantalla.
        let pp = ui.ctx().pixels_per_point();
        let w = rect.width().round().max(1.0) as i32;
        let h = rect.height().round().max(1.0) as i32;
        let pp_bits = pp.to_bits() as i32;
        if self.last_sent_resize != (w, h, pp_bits) {
            self.last_sent_resize = (w, h, pp_bits);
            if let Ok(mut s) = self.shared.lock() {
                s.view_w = w;
                s.view_h = h;
                s.scale = pp;
            }
            osr::was_resized(&self.shared);
        }

        // Textura desde el último frame de CEF.
        let seq = self.shared.lock().unwrap().frame_seq;
        if seq != self.last_seq {
            let frame = {
                let mut s = self.shared.lock().unwrap();
                if s.frame_seq == self.last_seq || s.frame_w == 0 || s.frame_h == 0 {
                    None
                } else {
                    self.last_seq = s.frame_seq;
                    let data = std::mem::take(&mut s.frame_rgba);
                    Some((s.frame_w, s.frame_h, data))
                }
            };
            if let Some((fw, fh, data)) = frame {
                let expected = fw as usize * fh as usize * 4;
                if data.len() == expected {
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [fw as usize, fh as usize],
                        &data,
                    );
                    let same_size = self
                        .tex
                        .as_ref()
                        .is_some_and(|t| {
                            t.resolution() == [fw as usize, fh as usize]
                        });
                    if same_size {
                        if let Some(tex) = &mut self.tex {
                            tex.set(image, egui::TextureOptions::LINEAR);
                        }
                    } else {
                        self.tex = Some(ui.ctx().load_texture(
                            "cef-osr",
                            image,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                }
            }
        }

        let painter = ui.painter();
        painter.rect_filled(rect, egui::CornerRadius::ZERO, p.bg);
        if let Some(tex) = &self.tex {
            painter.image(
                tex.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        } else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Esperando primer frame de CEF OSR…",
                egui::FontId::proportional(14.0),
                p.text_muted,
            );
        }
        // Borde fino para integrar el contenido en el marco oscuro.
        painter.rect_stroke(
            rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(1.0, p.border),
            egui::StrokeKind::Inside,
        );

        self.forward_input(ui, rect);
    }

    fn forward_input(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let events = ui.input(|i| i.events.clone());
        let pointer_pos = ui.input(|i| i.pointer.hover_pos());
        let in_web = pointer_pos.is_some_and(|p| rect.contains(p));
        if self.pointer_was_in_web && !in_web {
            let (x, y) = self.last_mouse;
            osr::mouse_move(&self.shared, x, y, 0, true);
        }
        self.pointer_was_in_web = in_web;
        if let Some(pos) = pointer_pos {
            if in_web {
                let x = (pos.x - rect.min.x).round() as i32;
                let y = (pos.y - rect.min.y).round() as i32;
                if (x, y) != self.last_mouse {
                    self.last_mouse = (x, y);
                    osr::mouse_move(&self.shared, x, y, 0, false);
                }
            }
        }

        for event in events {
            match event {
                egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    ..
                } => {
                    if rect.contains(pos) {
                        let x = (pos.x - rect.min.x).round() as i32;
                        let y = (pos.y - rect.min.y).round() as i32;
                        if pressed {
                            self.web_focused = true;
                            self.address_has_focus = false;
                            if let Some(id) = self.address_id {
                                ui.memory_mut(|m| m.surrender_focus(id));
                            }
                            osr::set_focus(&self.shared, true);
                            osr::mouse_move(&self.shared, x, y, 0, false);
                        }
                        let left = matches!(button, egui::PointerButton::Primary);
                        osr::mouse_click(&self.shared, x, y, left, !pressed);
                    }
                }
                egui::Event::MouseWheel { unit, delta, .. } => {
                    if in_web {
                        let (x, y) = self.last_mouse;
                        let scale = match unit {
                            egui::MouseWheelUnit::Line => 75.0,
                            egui::MouseWheelUnit::Page => rect.height() * 0.9,
                            egui::MouseWheelUnit::Point => 1.0,
                        };
                        osr::mouse_wheel(
                            &self.shared,
                            x,
                            y,
                            (delta.x * scale) as i32,
                            (delta.y * scale) as i32,
                        );
                    }
                }
                egui::Event::Text(text) if self.web_focused => {
                    for ch in text.chars() {
                        let vk = char_to_vk(ch).unwrap_or(self.last_key_vk);
                        let mut buf = [0u16; 2];
                        let units = ch.encode_utf16(&mut buf);
                        for &unit in units.iter() {
                            osr::key_event(
                                &self.shared,
                                KeyEventType::CHAR,
                                vk,
                                unit,
                                0,
                            );
                        }
                    }
                }
                egui::Event::Key {
                    key,
                    pressed,
                    repeat,
                    ..
                } if self.web_focused => {
                    if repeat {
                        continue;
                    }
                    if let Some(vk) = key_to_vk(key) {
                        self.last_key_vk = vk;
                        // RAWKEYDOWN/KEYUP sin carácter: el texto llega por Event::Text (CHAR),
                        // como recomienda CEF para teclado portátil en OSR.
                        osr::key_event(
                            &self.shared,
                            if pressed {
                                KeyEventType::RAWKEYDOWN
                            } else {
                                KeyEventType::KEYUP
                            },
                            vk,
                            0,
                            0,
                        );
                        if pressed && key == egui::Key::Enter {
                            osr::key_event(
                                &self.shared,
                                KeyEventType::CHAR,
                                13,
                                13,
                                0,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn key_to_vk(key: egui::Key) -> Option<i32> {
    use egui::Key::*;
    let vk = match key {
        Enter => 13,
        Backspace => 8,
        Tab => 9,
        Escape => 27,
        Space => 32,
        ArrowLeft => 37,
        ArrowUp => 38,
        ArrowRight => 39,
        ArrowDown => 40,
        PageUp => 33,
        PageDown => 34,
        Home => 36,
        End => 35,
        Insert => 45,
        Delete => 46,
        Num0 => 48,
        Num1 => 49,
        Num2 => 50,
        Num3 => 51,
        Num4 => 52,
        Num5 => 53,
        Num6 => 54,
        Num7 => 55,
        Num8 => 56,
        Num9 => 57,
        A => 65,
        B => 66,
        C => 67,
        D => 68,
        E => 69,
        F => 70,
        G => 71,
        H => 72,
        I => 73,
        J => 74,
        K => 75,
        L => 76,
        M => 77,
        N => 78,
        O => 79,
        P => 80,
        Q => 81,
        R => 82,
        S => 83,
        T => 84,
        U => 85,
        V => 86,
        W => 87,
        X => 88,
        Y => 89,
        Z => 90,
        F1 => 112,
        F2 => 113,
        F3 => 114,
        F4 => 115,
        F5 => 116,
        F6 => 117,
        F7 => 118,
        F8 => 119,
        F9 => 120,
        F10 => 121,
        F11 => 122,
        F12 => 123,
        Semicolon | Colon => 186,
        Equals | Plus => 187,
        Comma => 188,
        Minus => 189,
        Period => 190,
        Slash | Questionmark => 191,
        Backtick => 192,
        OpenBracket | OpenCurlyBracket => 219,
        Backslash | Pipe => 220,
        CloseBracket | CloseCurlyBracket => 221,
        Quote => 222,
        Exclamationmark => 49,
        _ => return None,
    };
    Some(vk)
}

fn char_to_vk(ch: char) -> Option<i32> {
    match ch {
        '\r' | '\n' => Some(13),
        '\u{8}' => Some(8),
        ' ' => Some(32),
        'a'..='z' => Some(ch.to_ascii_uppercase() as i32),
        'A'..='Z' => Some(ch as i32),
        '0'..='9' => Some(ch as i32),
        ';' | ':' => Some(186),
        '=' | '+' => Some(187),
        ',' => Some(188),
        '-' => Some(189),
        '.' => Some(190),
        '/' | '?' => Some(191),
        '`' => Some(192),
        '[' | '{' => Some(219),
        '\\' | '|' => Some(220),
        ']' | '}' => Some(221),
        '\'' => Some(222),
        '!' => Some(49),
        _ => None,
    }
}

impl eframe::App for JupiterEguiApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        BG
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let p = theme::Palette::of(ui.ctx());
        let url = self.shared.lock().unwrap().url.clone();
        if !url.is_empty() && url != self.last_url {
            self.last_url = url.clone();
            if !self.address_dirty {
                self.address = url;
            }
        }

        ui.painter()
            .rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, p.bg);
        ui.spacing_mut().item_spacing.y = 0.0;
        self.chrome(ui);
        self.web_view(ui);
    }
}
