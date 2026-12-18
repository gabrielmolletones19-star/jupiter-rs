//! Interfaz nativa en Rust con widgets de CEF Views: barra de pestañas, botones de
//! navegación, barra de direcciones y Escudos / Memory Saver. Sin renderer React, sin
//! HTTP local y sin Message Router: los clics llaman directo a las funciones de `browser`.

use cef::*;

use crate::icons::{self, Icon};
use crate::state::{NativeUi, Tab, state};

const BG_WINDOW: u32 = 0xFF0F1117;
const BG_TABSTRIP: u32 = 0xFF090B10;
const BG_TOOLBAR: u32 = 0xFF141925;
const BG_BOOKMARKS: u32 = 0xFF10131B;
const BG_FIELD: u32 = 0xFF0D1017;
const TEXT_BOOKMARK: u32 = 0xFFD5DAE3;
const MAX_BAR_BOOKMARKS: usize = 12;
const TEXT_ACTIVE: u32 = 0xFFEEF1F6;
const TEXT_DIM: u32 = 0xFF9AA3B2;
const TEXT_ON: u32 = 0xFFCFC8FF;
const TEXT_OFF: u32 = 0xFF7F8898;
const TEXT_KEEP: u32 = 0xFFFFD28A;
const RGB_ICON: [u8; 3] = [0xB9, 0xC0, 0xCF];
const RGB_DIM: [u8; 3] = [0x9A, 0xA3, 0xB2];
const RGB_OFF: [u8; 3] = [0x7F, 0x88, 0x98];
const RGB_KEEP: [u8; 3] = [0xFF, 0xD2, 0x8A];
const RGB_ACCENT: [u8; 3] = [0xCF, 0xC8, 0xFF];

#[derive(Clone, Copy)]
enum Action {
    Back,
    Forward,
    Reload,
    NewTab,
    ToggleBookmark,
    OpenBookmark(usize),
    OpenBookmarksPage,
    ToggleShields,
    ToggleKeepAwake,
    SleepActive,
    CloseTab(u32),
    ActivateTab(u32),
}

wrap_button_delegate! {
    struct ActionButton {
        action: Action,
        bg: u32,
    }
    impl ViewDelegate {
        fn on_theme_changed(&self, view: Option<&mut View>) {
            if let Some(view) = view {
                view.set_background_color(self.bg);
            }
        }
    }
    impl ButtonDelegate {
        fn on_button_pressed(&self, _button: Option<&mut Button>) {
            on_action(self.action);
        }
    }
}

wrap_textfield_delegate! {
    struct AddressDelegate {}
    impl ViewDelegate {
        fn on_theme_changed(&self, view: Option<&mut View>) {
            if let Some(view) = view {
                view.set_background_color(BG_FIELD);
            }
        }
    }
    impl TextfieldDelegate {
        // Los atajos globales se atienden antes de que el campo de texto los consuma
        // (Ctrl+W en un campo editable, si no, se interpretaría como borrar palabra).
        fn on_keyboard_event(
            &self,
            _textfield: Option<&mut Textfield>,
            event: Option<&KeyboardInputEvent>,
        ) -> i32 {
            let Some(ev) = event else { return 0 };
            if crate::shortcuts::handle(ev.windows_key_code, ev.modifiers, ev.type_) {
                return 1;
            }
            0
        }

        fn on_key_event(&self, textfield: Option<&mut Textfield>, event: Option<&KeyEvent>) -> i32 {
            if let (Some(tf), Some(ev)) = (textfield, event) {
                if ev.type_ == KeyEventType::KEYUP {
                    return 0;
                }
                // En Views el Enter puede llegar como RAWKEYDOWN, KEYDOWN o CHAR.
                let is_enter = ev.windows_key_code == 13 || ev.character == 13;
                if is_enter {
                    let text = CefString::from(&tf.text()).to_string();
                    crate::browser::navigate_from_input(&text);
                    crate::browser::focus_active_page();
                    return 1;
                }
                if ev.windows_key_code == 27 {
                    // Escape: restaurar la URL actual y volver al contenido de la página.
                    refresh_chrome();
                    crate::browser::focus_active_page();
                    return 1;
                }
            }
            0
        }
    }
}

wrap_panel_delegate! {
    struct BarDelegate {
        height: i32,
        color: u32,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 0,
                height: self.height,
            }
        }

        // CEF resetea el fondo al aplicar/cambiar el tema: hay que reaplicarlo.
        fn on_theme_changed(&self, view: Option<&mut View>) {
            if let Some(view) = view {
                view.set_background_color(self.color);
            }
        }
    }
    impl PanelDelegate {}
}

fn make_button(
    action: Action,
    text: &str,
    width: i32,
    height: i32,
    color: u32,
    bg: u32,
) -> LabelButton {
    let mut delegate = ActionButton::new(action, bg);
    let btn = label_button_create(Some(&mut delegate), Some(&CefString::from(text)))
        .expect("label_button_create");
    btn.set_minimum_size(Some(&Size { width, height }));
    btn.set_maximum_size(Some(&Size { width, height }));
    btn.set_ink_drop_enabled(0);
    btn.set_enabled_text_colors(color);
    View::from(&btn).set_background_color(bg);
    btn
}

fn apply_icon(btn: &LabelButton, icon: Icon, rgb: [u8; 3]) {
    let pix = icons::pixels(icon, rgb);
    if let Some(mut img) = image_create() {
        img.add_bitmap(
            1.0,
            icons::ICON as i32,
            icons::ICON as i32,
            ColorType::RGBA_8888,
            AlphaType::PREMULTIPLIED,
            Some(&pix),
        );
        btn.set_image(ButtonState::NORMAL, Some(&mut img));
        btn.set_image(ButtonState::HOVERED, Some(&mut img));
        btn.set_image(ButtonState::PRESSED, Some(&mut img));
    }
}

fn make_icon_button(
    action: Action,
    icon: Icon,
    rgb: [u8; 3],
    dim: Option<[u8; 3]>,
    width: i32,
    height: i32,
    bg: u32,
) -> LabelButton {
    let mut delegate = ActionButton::new(action, bg);
    let btn = label_button_create(Some(&mut delegate), Some(&CefString::from("")))
        .expect("label_button_create");
    btn.set_minimum_size(Some(&Size { width, height }));
    btn.set_maximum_size(Some(&Size { width, height }));
    btn.set_ink_drop_enabled(0);
    View::from(&btn).set_background_color(bg);
    apply_icon(&btn, icon, rgb);
    if let Some(dim) = dim {
        let pix = icons::pixels(icon, dim);
        if let Some(mut img) = image_create() {
            img.add_bitmap(
                1.0,
                icons::ICON as i32,
                icons::ICON as i32,
                ColorType::RGBA_8888,
                AlphaType::PREMULTIPLIED,
                Some(&pix),
            );
            btn.set_image(ButtonState::DISABLED, Some(&mut img));
        }
    }
    btn
}

/// Construye la interfaz nativa dentro de la ventana (llamado desde `on_window_created`).
pub fn build(window: &Window) {
    // ---- Barra de pestañas (40 px) ----
    let mut tabs_delegate = BarDelegate::new(40, BG_TABSTRIP);
    let tabstrip = panel_create(Some(&mut tabs_delegate)).expect("panel de pestañas");
    View::from(&tabstrip).set_background_color(BG_TABSTRIP);
    let _ = tabstrip.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 2,
        inside_border_horizontal_spacing: 6,
        ..Default::default()
    }));

    let plus_btn = make_icon_button(
        Action::NewTab,
        Icon::Plus,
        RGB_ICON,
        None,
        28,
        28,
        BG_TABSTRIP,
    );
    plus_btn.set_tooltip_text(Some(&CefString::from("Nueva pestaña (Ctrl+T)")));
    {
        let mut v = View::from(&plus_btn);
        tabstrip.add_child_view(Some(&mut v));
    }

    // ---- Barra de herramientas (52 px) ----
    let mut bar_delegate = BarDelegate::new(52, BG_TOOLBAR);
    let toolbar = panel_create(Some(&mut bar_delegate)).expect("panel de barra");
    View::from(&toolbar).set_background_color(BG_TOOLBAR);
    let toolbar_layout = toolbar.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 4,
        inside_border_horizontal_spacing: 8,
        ..Default::default()
    }));

    let back_btn = make_icon_button(
        Action::Back,
        Icon::Back,
        RGB_ICON,
        Some(RGB_OFF),
        32,
        32,
        BG_TOOLBAR,
    );
    back_btn.set_tooltip_text(Some(&CefString::from("Atrás (Alt+←)")));
    let forward_btn = make_icon_button(
        Action::Forward,
        Icon::Forward,
        RGB_ICON,
        Some(RGB_OFF),
        32,
        32,
        BG_TOOLBAR,
    );
    forward_btn.set_tooltip_text(Some(&CefString::from("Adelante (Alt+→)")));
    let reload_btn = make_icon_button(
        Action::Reload,
        Icon::Reload,
        RGB_ICON,
        None,
        32,
        32,
        BG_TOOLBAR,
    );
    reload_btn.set_tooltip_text(Some(&CefString::from("Recargar (F5 / Ctrl+R)")));

    let mut addr_delegate = AddressDelegate::new();
    let address = textfield_create(Some(&mut addr_delegate)).expect("campo de direcciones");
    address.set_placeholder_text(Some(&CefString::from("Busca o escribe una dirección")));
    address.set_accessible_name(Some(&CefString::from("Barra de direcciones")));
    View::from(&address).set_background_color(BG_FIELD);
    address.apply_text_color(TEXT_ACTIVE, None);

    let bookmark_btn = make_icon_button(
        Action::ToggleBookmark,
        Icon::Star,
        RGB_ICON,
        Some(RGB_OFF),
        32,
        32,
        BG_TOOLBAR,
    );
    bookmark_btn.set_tooltip_text(Some(&CefString::from("Añadir a marcadores (Ctrl+D)")));

    let keep_btn = make_icon_button(
        Action::ToggleKeepAwake,
        Icon::Pin,
        RGB_ICON,
        None,
        32,
        32,
        BG_TOOLBAR,
    );
    keep_btn.set_tooltip_text(Some(&CefString::from(
        "Mantener despierta esta pestaña (Memory Saver no la duerme)",
    )));
    let sleep_btn = make_icon_button(
        Action::SleepActive,
        Icon::Moon,
        RGB_ICON,
        None,
        32,
        32,
        BG_TOOLBAR,
    );
    sleep_btn.set_tooltip_text(Some(&CefString::from(
        "Dormir ahora esta pestaña: se pagina a disco y libera su RAM (clic en la pestaña para despertarla)",
    )));

    let shields_btn = make_button(
        Action::ToggleShields,
        "Escudos · 0",
        124,
        32,
        TEXT_ON,
        BG_TOOLBAR,
    );
    apply_icon(&shields_btn, Icon::Shield, RGB_ICON);
    shields_btn.set_tooltip_text(Some(&CefString::from(
        "Escudos: bloqueador de anuncios y rastreadores",
    )));

    for mut child in [
        View::from(&back_btn),
        View::from(&forward_btn),
        View::from(&reload_btn),
        View::from(&address),
        View::from(&bookmark_btn),
        View::from(&keep_btn),
        View::from(&sleep_btn),
        View::from(&shields_btn),
    ] {
        toolbar.add_child_view(Some(&mut child));
    }
    if let Some(layout) = &toolbar_layout {
        layout.set_flex_for_view(Some(&mut View::from(&address)), 1);
    }

    // ---- Barra de marcadores (32 px, se oculta si no hay marcadores o por preferencia) ----
    let mut bookmarks_delegate = BarDelegate::new(32, BG_BOOKMARKS);
    let bookmarks_bar = panel_create(Some(&mut bookmarks_delegate)).expect("panel marcadores");
    View::from(&bookmarks_bar).set_background_color(BG_BOOKMARKS);
    let _ = bookmarks_bar.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 4,
        inside_border_horizontal_spacing: 8,
        ..Default::default()
    }));

    // ---- Añadir las barras a la ventana ----
    {
        let mut v = View::from(&tabstrip);
        window.add_child_view(Some(&mut v));
    }
    {
        let mut v = View::from(&toolbar);
        window.add_child_view(Some(&mut v));
    }
    {
        let mut v = View::from(&bookmarks_bar);
        window.add_child_view(Some(&mut v));
    }

    {
        let mut st = state().lock().unwrap();
        st.ui = Some(NativeUi {
            tabstrip,
            toolbar,
            bookmarks_bar,
            bookmark_bar_buttons: Vec::new(),
            address,
            bookmark_btn,
            back_btn,
            forward_btn,
            reload_btn,
            keep_btn,
            sleep_btn,
            shields_btn,
            plus_btn,
        });
    }
    refresh_all();
}

/// Fondo de la ventana (se llama desde el delegado de ventana).
pub fn window_background() -> u32 {
    BG_WINDOW
}

fn on_action(action: Action) {
    match action {
        Action::Back => crate::browser::active_back(),
        Action::Forward => crate::browser::active_forward(),
        Action::Reload => crate::browser::active_reload(),
        Action::NewTab => crate::browser::new_tab(),
        Action::ToggleBookmark => crate::browser::toggle_bookmark_active(),
        Action::OpenBookmark(index) => {
            if let Some(bookmark) = crate::bookmarks::all().get(index) {
                crate::browser::navigate_active(&bookmark.url);
                crate::browser::focus_active_page();
            }
        }
        Action::OpenBookmarksPage => crate::browser::open_bookmarks(),
        Action::ToggleShields => {
            let shields = state().lock().unwrap().shields.clone();
            shields.toggle();
            refresh_chrome();
        }
        Action::ToggleKeepAwake => crate::browser::toggle_keep_awake_active(),
        Action::SleepActive => crate::browser::sleep_active(),
        Action::CloseTab(id) => {
            crate::browser::close_tab(id);
            crate::browser::ensure_tab();
        }
        Action::ActivateTab(id) => crate::browser::activate_tab(id),
    }
}

pub fn refresh_all() {
    refresh_tabs();
    refresh_chrome();
    refresh_bookmarks_bar();
}

/// Reconstruye la barra de marcadores nativa (chips clicables) según los marcadores y la config.
pub fn refresh_bookmarks_bar() {
    let bookmarks = crate::bookmarks::all();
    let mut st = state().lock().unwrap();
    let show = st.config.show_bookmarks_bar && !bookmarks.is_empty();
    let Some(ui) = st.ui.as_mut() else { return };
    let old = std::mem::take(&mut ui.bookmark_bar_buttons);
    for button in old {
        let mut view = View::from(&button);
        ui.bookmarks_bar.remove_child_view(Some(&mut view));
    }
    let bar_view = View::from(&ui.bookmarks_bar);
    bar_view.set_visible(if show { 1 } else { 0 });
    bar_view.invalidate_layout();
    if !show {
        return;
    }
    for (index, bookmark) in bookmarks.iter().take(MAX_BAR_BOOKMARKS).enumerate() {
        let title = if bookmark.title.trim().is_empty() {
            bookmark.url.clone()
        } else {
            bookmark.title.trim().to_string()
        };
        let label = truncate(&title, 24);
        let bg = BG_BOOKMARKS;
        let mut delegate = ActionButton::new(Action::OpenBookmark(index), bg);
        let Some(btn) =
            label_button_create(Some(&mut delegate), Some(&CefString::from(label.as_str())))
        else {
            continue;
        };
        btn.set_ink_drop_enabled(0);
        btn.set_maximum_size(Some(&Size {
            width: 190,
            height: 28,
        }));
        btn.set_tooltip_text(Some(&CefString::from(
            format!("{title}\n{}", bookmark.url).as_str(),
        )));
        btn.set_enabled_text_colors(TEXT_BOOKMARK);
        View::from(&btn).set_background_color(bg);
        let mut view = View::from(&btn);
        ui.bookmarks_bar.add_child_view(Some(&mut view));
        ui.bookmark_bar_buttons.push(btn);
    }
    if bookmarks.len() > MAX_BAR_BOOKMARKS {
        let label = format!("+{}", bookmarks.len() - MAX_BAR_BOOKMARKS);
        let mut delegate = ActionButton::new(Action::OpenBookmarksPage, BG_BOOKMARKS);
        if let Some(btn) =
            label_button_create(Some(&mut delegate), Some(&CefString::from(label.as_str())))
        {
            btn.set_ink_drop_enabled(0);
            btn.set_tooltip_text(Some(&CefString::from(
                "Ver todos los marcadores (Ctrl+Mayús+O)",
            )));
            btn.set_enabled_text_colors(TEXT_DIM);
            View::from(&btn).set_background_color(BG_BOOKMARKS);
            let mut view = View::from(&btn);
            ui.bookmarks_bar.add_child_view(Some(&mut view));
            ui.bookmark_bar_buttons.push(btn);
        }
    }
    ui.bookmarks_bar.layout();
    View::from(&ui.bookmarks_bar).invalidate_layout();
}

/// Lleva el foco a la barra de direcciones y selecciona su texto (Ctrl+L).
pub fn focus_address() {
    let st = state().lock().unwrap();
    if let Some(ui) = st.ui.as_ref() {
        View::from(&ui.address).request_focus();
        ui.address.select_all(0);
    }
}

/// Alterna pantalla completa de la ventana (F11).
pub fn toggle_fullscreen() {
    let st = state().lock().unwrap();
    if let Some(window) = st.window.as_ref() {
        let fullscreen = window.is_fullscreen() != 0;
        window.set_fullscreen(if fullscreen { 0 } else { 1 });
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

fn tab_label(tab: &Tab) -> String {
    let title = tab.title.trim();
    if title.is_empty() || title == "about:blank" || title == "Nueva pestaña" {
        "Nueva pestaña".to_string()
    } else {
        truncate(title, 24)
    }
}

/// Crea/actualiza los botones de cada pestaña y los reordena en la barra.
pub fn refresh_tabs() {
    let mut st = state().lock().unwrap();
    if st.ui.is_none() {
        return;
    }
    let active_id = st.active_id;
    for tab in st.tabs.iter_mut() {
        let label = tab_label(tab);
        if tab.title_btn.is_none() {
            let mut d = ActionButton::new(Action::ActivateTab(tab.id), BG_TABSTRIP);
            if let Some(btn) =
                label_button_create(Some(&mut d), Some(&CefString::from(label.as_str())))
            {
                btn.set_minimum_size(Some(&Size {
                    width: 132,
                    height: 28,
                }));
                btn.set_maximum_size(Some(&Size {
                    width: 220,
                    height: 28,
                }));
                btn.set_ink_drop_enabled(0);
                View::from(&btn).set_background_color(BG_TABSTRIP);
                tab.title_btn = Some(btn);
            }
        }
        if tab.close_btn.is_none() {
            let btn = make_icon_button(
                Action::CloseTab(tab.id),
                Icon::Close,
                RGB_DIM,
                None,
                22,
                28,
                BG_TABSTRIP,
            );
            btn.set_tooltip_text(Some(&CefString::from("Cerrar pestaña (Ctrl+W)")));
            tab.close_btn = Some(btn);
        }
        if let Some(btn) = &tab.title_btn {
            let active = active_id == Some(tab.id);
            // ● activa · ○ despierta · ◌ dormida (paginada a disco) · ★ fijada (no dormir)
            let (mark, color) = if tab.sleeping {
                ("◌", TEXT_OFF)
            } else if tab.keep_awake {
                ("★", TEXT_KEEP)
            } else if active {
                ("●", TEXT_ACTIVE)
            } else {
                ("○", TEXT_DIM)
            };
            let shown = format!("{mark} {label}");
            btn.set_text(Some(&CefString::from(shown.as_str())));
            btn.set_enabled_text_colors(color);
            let tip = if tab.sleeping {
                format!("{label}\nEn pausa (paginada a disco) · clic para despertar")
            } else if tab.url.is_empty() {
                label
            } else {
                format!("{label}\n{}", tab.url)
            };
            btn.set_tooltip_text(Some(&CefString::from(tip.as_str())));
        }
    }

    if let Some(ui) = st.ui.as_ref() {
        let mut old: Vec<View> = Vec::new();
        for tab in &st.tabs {
            if let Some(b) = &tab.title_btn {
                old.push(View::from(b));
            }
            if let Some(b) = &tab.close_btn {
                old.push(View::from(b));
            }
        }
        old.push(View::from(&ui.plus_btn));
        for v in old.iter_mut() {
            ui.tabstrip.remove_child_view(Some(v));
        }
        for tab in &st.tabs {
            if let Some(b) = &tab.title_btn {
                let mut v = View::from(b);
                ui.tabstrip.add_child_view(Some(&mut v));
            }
            if let Some(b) = &tab.close_btn {
                let mut v = View::from(b);
                ui.tabstrip.add_child_view(Some(&mut v));
            }
        }
        let mut v = View::from(&ui.plus_btn);
        ui.tabstrip.add_child_view(Some(&mut v));
    }
}

/// Actualiza la barra de direcciones, botones atrás/adelante, Escudos y Memory Saver.
pub fn refresh_chrome() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    let active = st.active_tab();
    let url = active
        .map(|t| t.url.as_str())
        .filter(|u| !u.is_empty() && *u != "about:blank" && !crate::state::is_internal_url(u))
        .unwrap_or("");
    let current = CefString::from(&ui.address.text()).to_string();
    if current != url {
        ui.address.set_text(Some(&CefString::from(url)));
    }
    let (back, fwd) = match active {
        Some(t) if t.view.is_some() => (t.history_idx > 0, t.history_idx + 1 < t.history.len()),
        _ => (false, false),
    };
    View::from(&ui.back_btn).set_enabled(back as i32);
    View::from(&ui.forward_btn).set_enabled(fwd as i32);

    // Memory Saver: Fijar / Dormir solo tienen sentido con una pestaña activa despierta.
    let has_active = active.is_some();
    let awake = active.map(|t| t.view.is_some()).unwrap_or(false);
    let keep = active.map(|t| t.keep_awake).unwrap_or(false);
    View::from(&ui.keep_btn).set_enabled(if has_active { 1 } else { 0 });
    View::from(&ui.sleep_btn).set_enabled(if awake { 1 } else { 0 });
    apply_icon(
        &ui.keep_btn,
        Icon::Pin,
        if keep { RGB_KEEP } else { RGB_ICON },
    );

    // Marcador de la pestaña web activa (estrella rellena en acento si ya está guardada).
    let bookmarkable =
        awake && !url.is_empty() && (url.starts_with("http://") || url.starts_with("https://"));
    let bookmarked = bookmarkable && crate::bookmarks::contains(url);
    View::from(&ui.bookmark_btn).set_enabled(if bookmarkable { 1 } else { 0 });
    apply_icon(
        &ui.bookmark_btn,
        Icon::Star,
        if bookmarked { RGB_ACCENT } else { RGB_ICON },
    );
    ui.bookmark_btn
        .set_tooltip_text(Some(&CefString::from(if bookmarked {
            "Quitar de marcadores (Ctrl+D)"
        } else {
            "Añadir a marcadores (Ctrl+D)"
        })));

    let count = st.shields.total_blocked();
    let enabled = st.shields.enabled();
    ui.shields_btn.set_text(Some(&CefString::from(
        format!("Escudos · {count}").as_str(),
    )));
    ui.shields_btn
        .set_enabled_text_colors(if enabled { TEXT_ON } else { TEXT_OFF });
    apply_icon(
        &ui.shields_btn,
        Icon::Shield,
        if enabled { RGB_ICON } else { RGB_OFF },
    );
}
