//! Interfaz nativa en Rust con widgets de CEF Views: barra de pestañas, botones de
//! navegación, barra de direcciones y Escudos / Memory Saver. Sin renderer React, sin
//! HTTP local y sin Message Router: los clics llaman directo a las funciones de `browser`.

use cef::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

use crate::icons::{self, Icon};
use crate::state::{NativeUi, Tab, state};

const BG_WINDOW: u32 = 0xFF080A10;
const BG_TABSTRIP: u32 = 0xFF090B13;
const BG_TOOLBAR: u32 = 0xFF101423;
const BG_BOOKMARKS: u32 = 0xFF0C0F1A;
const BG_FIELD: u32 = 0xFF171D30;
const BG_NAV: u32 = 0xFF151A2C;
const BG_CHIP: u32 = 0xFF1B2037;
const BG_HOVER: u32 = 0xFF252D4A;
const BG_PRESSED: u32 = 0xFF2F3A60;
const BG_TAB_HOVER: u32 = 0xFF151A2B;
const TEXT_BOOKMARK: u32 = 0xFFD9E1F2;
const MAX_BAR_BOOKMARKS: usize = 12;
const TEXT_ACTIVE: u32 = 0xFFF7F9FF;
const TEXT_DIM: u32 = 0xFF9AA5C2;
const TEXT_OFF: u32 = 0xFF727D9B;
const TEXT_KEEP: u32 = 0xFFFFD28A;
const TEXT_PLAY: u32 = 0xFF7EE2A8;
const RGB_ICON: [u8; 3] = [0xE0, 0xE7, 0xFA];
const RGB_DIM: [u8; 3] = [0x93, 0x9F, 0xBD];
const RGB_OFF: [u8; 3] = [0x72, 0x7D, 0x9B];
const RGB_KEEP: [u8; 3] = [0xFF, 0xD2, 0x8A];
const SUGGEST_ROW_HEIGHT: i32 = 36;

/// Mezcla un color ARGB oscuro con un RGB de acento (para tintes de pestaña/chips).
fn mix_color(base: u32, rgb: [u8; 3], amount: f32) -> u32 {
    let br = ((base >> 16) & 0xFF) as f32;
    let bg = ((base >> 8) & 0xFF) as f32;
    let bb = (base & 0xFF) as f32;
    let t = amount.clamp(0.0, 1.0);
    let r = (br * (1.0 - t) + rgb[0] as f32 * t).round() as u32;
    let g = (bg * (1.0 - t) + rgb[1] as f32 * t).round() as u32;
    let b = (bb * (1.0 - t) + rgb[2] as f32 * t).round() as u32;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

#[derive(Clone, Copy)]
enum Action {
    Back,
    Forward,
    Reload,
    NewTab,
    ToggleBookmark,
    OpenBookmark(usize),
    OpenBookmarksPage,
    OpenShields,
    ToggleKeepAwake,
    SleepActive,
    CloseTab(u32),
    ActivateTab(u32),
    OpenSettings,
    OpenDownloads,
    AcceptSuggestion(usize),
    FindPrev,
    FindNext,
    CloseFind,
    Noop,
}

// Ejecuta la acción de un botón en el siguiente ciclo del hilo UI. Es imprescindible no hacerlo
// dentro de `on_button_pressed`: acciones como activar o cerrar pestaña reconstruyen o eliminan
// los botones de la barra (incluido el que se acaba de pulsar) y destruir un view de CEF Views
// en medio de su evento de clic tumba el proceso.
wrap_task! {
    struct DeferredAction {
        action: Action,
    }
    impl Task {
        fn execute(&self) {
            on_action(self.action);
        }
    }
}

wrap_button_delegate! {
    struct ActionButton {
        action: Action,
        bg: u32,
        hover_bg: u32,
        press_bg: u32,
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
            let mut task = DeferredAction::new(self.action);
            post_task(ThreadId::UI, Some(&mut task));
        }

        fn on_button_state_changed(&self, button: Option<&mut Button>) {
            let Some(button) = button else { return };
            let state = button.state();
            let color = if state == ButtonState::HOVERED {
                self.hover_bg
            } else if state == ButtonState::PRESSED {
                self.press_bg
            } else {
                self.bg
            };
            View::from(&*button).set_background_color(color);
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

        fn on_after_user_action(&self, textfield: Option<&mut Textfield>) {
            if let Some(tf) = textfield {
                let text = CefString::from(&tf.text()).to_string();
                update_suggestions(&text);
            }
        }

        fn on_key_event(&self, textfield: Option<&mut Textfield>, event: Option<&KeyEvent>) -> i32 {
            if let (Some(tf), Some(ev)) = (textfield, event) {
                if ev.type_ == KeyEventType::KEYUP {
                    return 0;
                }
                const VK_UP: i32 = 38;
                const VK_DOWN: i32 = 40;
                if ev.windows_key_code == VK_DOWN && has_suggestions() {
                    suggestion_move(1);
                    return 1;
                }
                if ev.windows_key_code == VK_UP && has_suggestions() {
                    suggestion_move(-1);
                    return 1;
                }
                // En Views el Enter puede llegar como RAWKEYDOWN, KEYDOWN o CHAR.
                let is_enter = ev.windows_key_code == 13 || ev.character == 13;
                if is_enter {
                    if accept_selected_suggestion() {
                        return 1;
                    }
                    let text = CefString::from(&tf.text()).to_string();
                    crate::browser::navigate_from_input(&text);
                    crate::browser::focus_active_page();
                    return 1;
                }
                if ev.windows_key_code == 27 {
                    if has_suggestions() {
                        close_suggestions();
                        return 1;
                    }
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

// Barra de búsqueda en página (Ctrl+F): texto, contador y botones anterior/siguiente/cerrar.
wrap_textfield_delegate! {
    struct FindDelegate {}
    impl ViewDelegate {
        fn on_theme_changed(&self, view: Option<&mut View>) {
            if let Some(view) = view {
                view.set_background_color(BG_FIELD);
            }
        }
    }
    impl TextfieldDelegate {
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

        fn on_after_user_action(&self, textfield: Option<&mut Textfield>) {
            if let Some(tf) = textfield {
                let text = CefString::from(&tf.text()).to_string();
                crate::browser::find_update(&text);
            }
        }

        fn on_key_event(&self, _textfield: Option<&mut Textfield>, event: Option<&KeyEvent>) -> i32 {
            let Some(ev) = event else { return 0 };
            if ev.type_ == KeyEventType::KEYUP {
                return 0;
            }
            let is_enter = ev.windows_key_code == 13 || ev.character == 13;
            if is_enter {
                let shift = ev.modifiers & 2 != 0;
                crate::browser::find_next(!shift);
                return 1;
            }
            if ev.windows_key_code == 27 {
                crate::browser::close_find();
                crate::browser::focus_active_page();
                return 1;
            }
            0
        }
    }
}

// Panel de sugerencias con altura dinámica según cuántas filas tenga.
wrap_panel_delegate! {
    struct SuggestDelegate {
        color: u32,
        height: Arc<AtomicI32>,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 0,
                height: self.height.load(Ordering::Relaxed),
            }
        }

        fn on_theme_changed(&self, view: Option<&mut View>) {
            if let Some(view) = view {
                view.set_background_color(self.color);
            }
        }
    }
    impl PanelDelegate {}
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
    let mut delegate = ActionButton::new(action, bg, BG_HOVER, BG_PRESSED);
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

/// Pinta el favicon (16 px a 1x y 32 px a 2x) en el botón de la pestaña.
fn apply_favicon(btn: &LabelButton, fav: &crate::favicon::FaviconData) {
    if let Some(mut img) = image_create() {
        img.add_bitmap(
            1.0,
            16,
            16,
            ColorType::RGBA_8888,
            AlphaType::PREMULTIPLIED,
            Some(&fav.px16),
        );
        img.add_bitmap(
            2.0,
            32,
            32,
            ColorType::RGBA_8888,
            AlphaType::PREMULTIPLIED,
            Some(&fav.px32),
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
    make_icon_button_custom(
        action, icon, rgb, dim, width, height, bg, BG_HOVER, BG_PRESSED,
    )
}

#[allow(clippy::too_many_arguments)]
fn make_icon_button_custom(
    action: Action,
    icon: Icon,
    rgb: [u8; 3],
    dim: Option<[u8; 3]>,
    width: i32,
    height: i32,
    bg: u32,
    hover: u32,
    press: u32,
) -> LabelButton {
    let mut delegate = ActionButton::new(action, bg, hover, press);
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

fn apply_orb(btn: &LabelButton) {
    let pix = icons::premultiply_rgba(icons::LOGO_32);
    if let Some(mut img) = image_create() {
        img.add_bitmap(
            1.0,
            icons::LOGO_32_SIZE as i32,
            icons::LOGO_32_SIZE as i32,
            ColorType::RGBA_8888,
            AlphaType::PREMULTIPLIED,
            Some(&pix),
        );
        btn.set_image(ButtonState::NORMAL, Some(&mut img));
        btn.set_image(ButtonState::HOVERED, Some(&mut img));
        btn.set_image(ButtonState::PRESSED, Some(&mut img));
    }
}

/// Pone el logo de Jupiter como icono de la ventana (titlebar/alt-tab en CEF Views).
fn apply_window_icon(window: &Window) {
    use cef::ImplWindow;
    if let Some(mut img) = image_create() {
        let p32 = icons::premultiply_rgba(icons::LOGO_32);
        img.add_bitmap(
            1.0,
            icons::LOGO_32_SIZE as i32,
            icons::LOGO_32_SIZE as i32,
            ColorType::RGBA_8888,
            AlphaType::PREMULTIPLIED,
            Some(&p32),
        );
        let p64 = icons::premultiply_rgba(icons::LOGO_64);
        img.add_bitmap(
            2.0,
            icons::LOGO_64_SIZE as i32,
            icons::LOGO_64_SIZE as i32,
            ColorType::RGBA_8888,
            AlphaType::PREMULTIPLIED,
            Some(&p64),
        );
        window.set_window_icon(Some(&mut img));
    }
}

/// Construye la interfaz nativa dentro de la ventana (llamado desde `on_window_created`).
pub fn build(window: &Window) {
    apply_window_icon(window);
    // ---- Barra de pestañas (44 px) ----
    let mut tabs_delegate = BarDelegate::new(44, BG_TABSTRIP);
    let tabstrip = panel_create(Some(&mut tabs_delegate)).expect("panel de pestañas");
    View::from(&tabstrip).set_background_color(BG_TABSTRIP);
    let _ = tabstrip.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 4,
        inside_border_horizontal_spacing: 8,
        ..Default::default()
    }));

    let orb_btn = make_button(Action::NewTab, "", 32, 32, TEXT_ACTIVE, BG_TABSTRIP);
    apply_orb(&orb_btn);
    orb_btn.set_tooltip_text(Some(&CefString::from("Jupiter · Nueva pestaña (Ctrl+T)")));
    orb_btn.set_accessible_name(Some(&CefString::from("Jupiter: nueva pestaña (Ctrl+T)")));
    {
        let mut v = View::from(&orb_btn);
        tabstrip.add_child_view(Some(&mut v));
    }

    let plus_btn = make_icon_button(
        Action::NewTab,
        Icon::Plus,
        RGB_ICON,
        None,
        30,
        30,
        BG_CHIP,
    );
    plus_btn.set_tooltip_text(Some(&CefString::from("Nueva pestaña (Ctrl+T)")));
    plus_btn.set_accessible_name(Some(&CefString::from("Nueva pestaña (Ctrl+T)")));
    {
        let mut v = View::from(&plus_btn);
        tabstrip.add_child_view(Some(&mut v));
    }

    // ---- Barra de herramientas (56 px) ----
    let mut bar_delegate = BarDelegate::new(56, BG_TOOLBAR);
    let toolbar = panel_create(Some(&mut bar_delegate)).expect("panel de barra");
    View::from(&toolbar).set_background_color(BG_TOOLBAR);
    let toolbar_layout = toolbar.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 7,
        inside_border_horizontal_spacing: 10,
        ..Default::default()
    }));

    let back_btn = make_icon_button(
        Action::Back,
        Icon::Back,
        RGB_ICON,
        Some(RGB_OFF),
        34,
        34,
        BG_NAV,
    );
    back_btn.set_tooltip_text(Some(&CefString::from("Atrás (Alt+←)")));
    back_btn.set_accessible_name(Some(&CefString::from("Atrás (Alt+Izquierda)")));
    let forward_btn = make_icon_button(
        Action::Forward,
        Icon::Forward,
        RGB_ICON,
        Some(RGB_OFF),
        34,
        34,
        BG_NAV,
    );
    forward_btn.set_tooltip_text(Some(&CefString::from("Adelante (Alt+→)")));
    forward_btn.set_accessible_name(Some(&CefString::from("Adelante (Alt+Derecha)")));
    let reload_btn = make_icon_button(
        Action::Reload,
        Icon::Reload,
        RGB_ICON,
        None,
        34,
        34,
        BG_NAV,
    );
    reload_btn.set_tooltip_text(Some(&CefString::from("Recargar (F5 / Ctrl+R)")));
    reload_btn.set_accessible_name(Some(&CefString::from("Recargar página (F5 / Ctrl+R)")));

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
        34,
        34,
        BG_NAV,
    );
    bookmark_btn.set_tooltip_text(Some(&CefString::from("Añadir a marcadores (Ctrl+D)")));
    bookmark_btn.set_accessible_name(Some(&CefString::from("Añadir a marcadores (Ctrl+D)")));

    let keep_btn = make_icon_button(
        Action::ToggleKeepAwake,
        Icon::Pin,
        RGB_ICON,
        None,
        34,
        34,
        BG_NAV,
    );
    keep_btn.set_tooltip_text(Some(&CefString::from(
        "Mantener despierta esta pestaña (Memory Saver no la duerme)",
    )));
    keep_btn.set_accessible_name(Some(&CefString::from(
        "Mantener despierta esta pestaña (Memory Saver no la duerme)",
    )));
    let sleep_btn = make_icon_button(
        Action::SleepActive,
        Icon::Moon,
        RGB_ICON,
        None,
        34,
        34,
        BG_NAV,
    );
    sleep_btn.set_tooltip_text(Some(&CefString::from(
        "Dormir ahora esta pestaña: se pagina a disco y libera su RAM (clic en la pestaña para despertarla)",
    )));
    sleep_btn.set_accessible_name(Some(&CefString::from(
        "Dormir ahora esta pestaña (paginarla a disco y liberar su RAM)",
    )));

    let memory_btn = make_button(
        Action::OpenSettings,
        "◌ 0 · ~0 MB",
        132,
        34,
        TEXT_DIM,
        BG_CHIP,
    );
    memory_btn.set_tooltip_text(Some(&CefString::from(
        "Memory Saver: pestañas dormidas y RAM estimada liberada en esta sesión (clic para Ajustes)",
    )));
    memory_btn.set_accessible_name(Some(&CefString::from(
        "Memory Saver: pestañas dormidas y RAM liberada (abrir Ajustes)",
    )));

    let downloads_btn = make_button(
        Action::OpenDownloads,
        "↓ 0",
        86,
        34,
        TEXT_DIM,
        BG_CHIP,
    );
    downloads_btn.set_tooltip_text(Some(&CefString::from(
        "Descargas: clic para abrir la página de Descargas",
    )));
    downloads_btn.set_accessible_name(Some(&CefString::from(
        "Descargas: abrir la página de Descargas",
    )));

    let shield_color = state()
        .lock()
        .ok()
        .map(|st| crate::page_theme::ui_accent(&st.config).1)
        .unwrap_or_else(|| {
            crate::page_theme::accent_by_id(crate::page_theme::DEFAULT_ACCENT).u32_text
        });
    let shields_btn = make_button(
        Action::OpenShields,
        "Escudos · 0",
        132,
        34,
        shield_color,
        BG_CHIP,
    );
    apply_icon(&shields_btn, Icon::Shield, RGB_ICON);
    shields_btn.set_tooltip_text(Some(&CefString::from(
        "Escudos: bloqueador de anuncios y rastreadores · clic para abrir el panel del sitio",
    )));
    shields_btn.set_accessible_name(Some(&CefString::from(
        "Escudos: bloqueador de anuncios y rastreadores (abrir panel del sitio)",
    )));

    let settings_btn = make_icon_button(
        Action::OpenSettings,
        Icon::Gear,
        RGB_ICON,
        None,
        34,
        34,
        BG_NAV,
    );
    settings_btn.set_tooltip_text(Some(&CefString::from("Ajustes (Ctrl+,)")));
    settings_btn.set_accessible_name(Some(&CefString::from("Ajustes (Ctrl+,)")));

    for mut child in [
        View::from(&back_btn),
        View::from(&forward_btn),
        View::from(&reload_btn),
        View::from(&address),
        View::from(&bookmark_btn),
        View::from(&keep_btn),
        View::from(&sleep_btn),
        View::from(&memory_btn),
        View::from(&downloads_btn),
        View::from(&shields_btn),
        View::from(&settings_btn),
    ] {
        toolbar.add_child_view(Some(&mut child));
    }
    if let Some(layout) = &toolbar_layout {
        layout.set_flex_for_view(Some(&mut View::from(&address)), 1);
    }

    // ---- Barra de búsqueda en página (40 px, oculta hasta Ctrl+F) ----
    let mut find_bar_delegate = BarDelegate::new(40, BG_TOOLBAR);
    let find_bar = panel_create(Some(&mut find_bar_delegate)).expect("panel buscar");
    View::from(&find_bar).set_background_color(BG_TOOLBAR);
    let find_layout = find_bar.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 6,
        inside_border_horizontal_spacing: 10,
        ..Default::default()
    }));
    let mut find_input_delegate = FindDelegate::new();
    let find_input = textfield_create(Some(&mut find_input_delegate)).expect("campo buscar");
    find_input.set_placeholder_text(Some(&CefString::from(
        "Buscar en la página (Enter siguiente · Mayús+Enter anterior · Esc cerrar)",
    )));
    find_input.set_accessible_name(Some(&CefString::from("Buscar en la página")));
    View::from(&find_input).set_background_color(BG_FIELD);
    find_input.apply_text_color(TEXT_ACTIVE, None);
    let find_label = make_button(Action::Noop, "", 76, 28, TEXT_DIM, BG_NAV);
    find_label.set_accessible_name(Some(&CefString::from("Resultados de búsqueda en la página")));
    let find_prev_btn = make_button(Action::FindPrev, "‹", 30, 28, TEXT_ACTIVE, BG_NAV);
    find_prev_btn.set_tooltip_text(Some(&CefString::from("Coincidencia anterior")));
    find_prev_btn.set_accessible_name(Some(&CefString::from("Coincidencia anterior")));
    let find_next_btn = make_button(Action::FindNext, "›", 30, 28, TEXT_ACTIVE, BG_NAV);
    find_next_btn.set_tooltip_text(Some(&CefString::from("Siguiente coincidencia")));
    find_next_btn.set_accessible_name(Some(&CefString::from("Siguiente coincidencia")));
    let find_close_btn = make_icon_button(
        Action::CloseFind,
        Icon::Close,
        RGB_DIM,
        None,
        28,
        28,
        BG_TOOLBAR,
    );
    find_close_btn.set_tooltip_text(Some(&CefString::from("Cerrar búsqueda (Esc)")));
    find_close_btn.set_accessible_name(Some(&CefString::from("Cerrar búsqueda (Esc)")));
    for mut child in [
        View::from(&find_input),
        View::from(&find_label),
        View::from(&find_prev_btn),
        View::from(&find_next_btn),
        View::from(&find_close_btn),
    ] {
        find_bar.add_child_view(Some(&mut child));
    }
    if let Some(layout) = &find_layout {
        layout.set_flex_for_view(Some(&mut View::from(&find_input)), 1);
    }
    View::from(&find_bar).set_visible(0);

    // ---- Panel de autocompletado (debajo de la barra de direcciones, oculto) ----
    let suggest_height = Arc::new(AtomicI32::new(0));
    let mut suggest_delegate = SuggestDelegate::new(BG_FIELD, suggest_height.clone());
    let suggest_panel = panel_create(Some(&mut suggest_delegate)).expect("panel sugerencias");
    View::from(&suggest_panel).set_background_color(BG_FIELD);
    let _ = suggest_panel.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 0,
        cross_axis_alignment: AxisAlignment::STRETCH,
        between_child_spacing: 0,
        ..Default::default()
    }));
    View::from(&suggest_panel).set_visible(0);

    // ---- Barra de marcadores (34 px, se oculta si no hay marcadores o por preferencia) ----
    let mut bookmarks_delegate = BarDelegate::new(34, BG_BOOKMARKS);
    let bookmarks_bar = panel_create(Some(&mut bookmarks_delegate)).expect("panel marcadores");
    View::from(&bookmarks_bar).set_background_color(BG_BOOKMARKS);
    let _ = bookmarks_bar.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 6,
        inside_border_horizontal_spacing: 10,
        ..Default::default()
    }));

    // ---- Añadir las barras a la ventana (orden vertical) ----
    {
        let mut v = View::from(&tabstrip);
        window.add_child_view(Some(&mut v));
    }
    {
        let mut v = View::from(&toolbar);
        window.add_child_view(Some(&mut v));
    }
    {
        let mut v = View::from(&find_bar);
        window.add_child_view(Some(&mut v));
    }
    {
        let mut v = View::from(&suggest_panel);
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
            memory_btn,
            downloads_btn,
            shields_btn,
            plus_btn,
            settings_btn,
            suggest_panel,
            suggest_buttons: Vec::new(),
            suggest_height,
            suggestions: Vec::new(),
            suggestion_index: None,
            find_bar,
            find_input,
            find_label,
            find_prev_btn,
            find_next_btn,
            find_close_btn,
        });
    }
    refresh_all();
}

/// Fondo de la ventana (se llama desde el delegado de ventana). Con Mica activado en
/// Windows 11 se deja transparente para que DWM pinte el fondo del sistema.
pub fn window_background() -> u32 {
    let mica = cfg!(target_os = "windows")
        && crate::state::STATE
            .get()
            .and_then(|m| m.lock().ok().map(|st| st.config.mica))
            .unwrap_or(false);
    if mica { 0x00000000 } else { BG_WINDOW }
}

/// Reaplica el fondo de ventana y los atributos DWM tras cambiar tema/Mica en Ajustes.
pub fn apply_window_theme() {
    let window = state().lock().ok().and_then(|st| st.window.clone());
    if let Some(window) = window {
        window.set_background_color(window_background());
        crate::win_chrome::apply(&window);
    }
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
        Action::OpenShields => crate::browser::open_shields(),
        Action::ToggleKeepAwake => crate::browser::toggle_keep_awake_active(),
        Action::SleepActive => crate::browser::sleep_active(),
        Action::CloseTab(id) => {
            crate::browser::close_tab(id);
            crate::browser::ensure_tab();
        }
        Action::ActivateTab(id) => crate::browser::activate_tab(id),
        Action::OpenSettings => crate::browser::open_settings(),
        Action::OpenDownloads => crate::browser::open_downloads(),
        Action::AcceptSuggestion(index) => crate::browser::accept_suggestion(index),
        Action::FindPrev => crate::browser::find_next(false),
        Action::FindNext => crate::browser::find_next(true),
        Action::CloseFind => {
            crate::browser::close_find();
            crate::browser::focus_active_page();
        }
        Action::Noop => {}
    }
}

/// Texto de la URL sin protocolo ni `www.` para mostrarlo compacto en sugerencias.
fn shorten_url(url: &str) -> String {
    let s = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let s = s.strip_prefix("www.").unwrap_or(s);
    truncate(s.trim_end_matches('/'), 70)
}

/// Rehace el panel de autocompletado según lo escrito en la dirección (historial + marcadores).
pub fn update_suggestions(query: &str) {
    let suggestions = if query.trim().is_empty() {
        Vec::new()
    } else {
        let history = crate::history::recent();
        let marks = crate::bookmarks::all();
        crate::autocomplete::suggestions(query, &history, &marks, crate::autocomplete::MAX_SUGGESTIONS)
    };
    let mut st = state().lock().unwrap();
    let Some(ui) = st.ui.as_mut() else { return };
    let old = std::mem::take(&mut ui.suggest_buttons);
    for button in old {
        let mut view = View::from(&button);
        ui.suggest_panel.remove_child_view(Some(&mut view));
    }
    ui.suggestions = suggestions;
    ui.suggestion_index = None;
    let count = ui.suggestions.len();
    if count == 0 {
        ui.suggest_height.store(0, Ordering::Relaxed);
        View::from(&ui.suggest_panel).set_visible(0);
        ui.suggest_panel.layout();
        View::from(&ui.suggest_panel).invalidate_layout();
        return;
    }
    ui.suggest_height
        .store((count as i32) * SUGGEST_ROW_HEIGHT, Ordering::Relaxed);
    let rows: Vec<(usize, String, String)> = ui
        .suggestions
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let prefix = if s.bookmark { "★ " } else { "  " };
            let label = format!(
                "{prefix}{}  —  {}",
                truncate(&s.title, 44),
                shorten_url(&s.url)
            );
            (i, label, s.url.clone())
        })
        .collect();
    for (i, label, url) in rows {
        let mut delegate = ActionButton::new(Action::AcceptSuggestion(i), BG_FIELD, BG_HOVER, BG_PRESSED);
        let Some(btn) =
            label_button_create(Some(&mut delegate), Some(&CefString::from(label.as_str())))
        else {
            continue;
        };
        btn.set_ink_drop_enabled(0);
        btn.set_minimum_size(Some(&Size {
            width: 100,
            height: SUGGEST_ROW_HEIGHT,
        }));
        btn.set_maximum_size(Some(&Size {
            width: 4000,
            height: SUGGEST_ROW_HEIGHT,
        }));
        btn.set_tooltip_text(Some(&CefString::from(url.as_str())));
        btn.set_enabled_text_colors(TEXT_BOOKMARK);
        View::from(&btn).set_background_color(BG_FIELD);
        let mut view = View::from(&btn);
        ui.suggest_panel.add_child_view(Some(&mut view));
        ui.suggest_buttons.push(btn);
    }
    View::from(&ui.suggest_panel).set_visible(1);
    ui.suggest_panel.layout();
    View::from(&ui.suggest_panel).invalidate_layout();
}

/// ¿Hay sugerencias visibles en la barra de direcciones?
pub fn has_suggestions() -> bool {
    let st = state().lock().unwrap();
    st.ui
        .as_ref()
        .map(|ui| !ui.suggestions.is_empty())
        .unwrap_or(false)
}

/// Mueve la selección del autocompletado (`+1` abajo, `-1` arriba) con la lista abierta.
pub fn suggestion_move(delta: i32) -> bool {
    let mut st = state().lock().unwrap();
    let (accent_rgb, accent_text) = crate::page_theme::ui_accent(&st.config);
    let Some(ui) = st.ui.as_mut() else {
        return false;
    };
    let len = ui.suggestions.len();
    if len == 0 {
        return false;
    }
    let next = match ui.suggestion_index {
        Some(i) => {
            if delta > 0 {
                (i + 1) % len
            } else {
                (i + len - 1) % len
            }
        }
        None => {
            if delta > 0 {
                0
            } else {
                len - 1
            }
        }
    };
    ui.suggestion_index = Some(next);
    let selected_bg = mix_color(BG_FIELD, accent_rgb, 0.30);
    for (i, btn) in ui.suggest_buttons.iter().enumerate() {
        let selected = i == next;
        btn.set_enabled_text_colors(if selected { accent_text } else { TEXT_BOOKMARK });
        let view = View::from(btn);
        view.set_background_color(if selected { selected_bg } else { BG_FIELD });
    }
    true
}

/// Acepta con Enter la sugerencia seleccionada (si hay una).
pub fn accept_selected_suggestion() -> bool {
    let index = {
        let st = state().lock().unwrap();
        st.ui.as_ref().and_then(|ui| ui.suggestion_index)
    };
    if let Some(index) = index {
        crate::browser::accept_suggestion(index);
        true
    } else {
        false
    }
}

/// Oculta y limpia el panel de autocompletado.
pub fn close_suggestions() {
    let mut st = state().lock().unwrap();
    let Some(ui) = st.ui.as_mut() else { return };
    let old = std::mem::take(&mut ui.suggest_buttons);
    for button in old {
        let mut view = View::from(&button);
        ui.suggest_panel.remove_child_view(Some(&mut view));
    }
    ui.suggestions.clear();
    ui.suggestion_index = None;
    ui.suggest_height.store(0, Ordering::Relaxed);
    View::from(&ui.suggest_panel).set_visible(0);
    ui.suggest_panel.layout();
    View::from(&ui.suggest_panel).invalidate_layout();
}

/// Muestra la barrita de búsqueda en página y enfoca su campo.
pub fn show_find_bar() {
    {
        let st = state().lock().unwrap();
        let Some(ui) = st.ui.as_ref() else { return };
        View::from(&ui.find_bar).set_visible(1);
        View::from(&ui.find_bar).invalidate_layout();
        View::from(&ui.find_input).request_focus();
        ui.find_input.select_all(0);
    }
    refresh_find_label();
}

/// Oculta la barrita de búsqueda en página.
pub fn hide_find_bar() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    View::from(&ui.find_bar).set_visible(0);
    View::from(&ui.find_bar).invalidate_layout();
    ui.find_input.set_text(Some(&CefString::from("")));
    ui.find_label.set_text(Some(&CefString::from("")));
}

/// Actualiza el contador `actual / total` de la búsqueda en página.
pub fn refresh_find_label() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    let has_text = !CefString::from(&ui.find_input.text()).to_string().trim().is_empty();
    let text = if st.find_count > 0 {
        format!("{} / {}", st.find_ordinal.max(1), st.find_count)
    } else if has_text {
        "0 / 0".to_string()
    } else {
        String::new()
    };
    ui.find_label.set_text(Some(&CefString::from(text.as_str())));
    let name = if text.is_empty() {
        "Resultados de búsqueda en la página".to_string()
    } else {
        format!("Resultados de búsqueda: {text}")
    };
    ui.find_label
        .set_accessible_name(Some(&CefString::from(name.as_str())));
}

/// Texto actual de la barrita de búsqueda en página.
pub fn find_query() -> String {
    let st = state().lock().unwrap();
    st.ui
        .as_ref()
        .map(|ui| CefString::from(&ui.find_input.text()).to_string())
        .unwrap_or_default()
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
        let mut delegate = ActionButton::new(Action::OpenBookmark(index), bg, BG_HOVER, BG_PRESSED);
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
        btn.set_accessible_name(Some(&CefString::from(
            format!("Marcador: {title}").as_str(),
        )));
        btn.set_enabled_text_colors(TEXT_BOOKMARK);
        View::from(&btn).set_background_color(bg);
        let mut view = View::from(&btn);
        ui.bookmarks_bar.add_child_view(Some(&mut view));
        ui.bookmark_bar_buttons.push(btn);
    }
    if bookmarks.len() > MAX_BAR_BOOKMARKS {
        let label = format!("+{}", bookmarks.len() - MAX_BAR_BOOKMARKS);
        let mut delegate = ActionButton::new(Action::OpenBookmarksPage, BG_BOOKMARKS, BG_HOVER, BG_PRESSED);
        if let Some(btn) =
            label_button_create(Some(&mut delegate), Some(&CefString::from(label.as_str())))
        {
            btn.set_ink_drop_enabled(0);
            btn.set_tooltip_text(Some(&CefString::from(
                "Ver todos los marcadores (Ctrl+Mayús+O)",
            )));
            btn.set_accessible_name(Some(&CefString::from(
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
        if tab.incognito {
            "Nueva pestaña privada".to_string()
        } else {
            "Nueva pestaña".to_string()
        }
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
    let (accent_rgb, accent_text) = crate::page_theme::ui_accent(&st.config);
    let active_bg = mix_color(0xFF121627, accent_rgb, 0.30);
    let active_hover = mix_color(active_bg, [0xFF, 0xFF, 0xFF], 0.08);
    let active_press = mix_color(active_bg, [0xFF, 0xFF, 0xFF], 0.16);
    let mut removed: Vec<View> = Vec::new();
    for tab in st.tabs.iter_mut() {
        let active = active_id == Some(tab.id);
        let tab_bg = if active { active_bg } else { BG_TABSTRIP };
        let tab_hover = if active { active_hover } else { BG_TAB_HOVER };
        let tab_press = if active { active_press } else { BG_PRESSED };
        let label = tab_label(tab);
        let rebuild = tab.title_btn.is_none()
            || tab.close_btn.is_none()
            || tab.title_active != active
            || tab.title_bg != tab_bg;
        if rebuild {
            if let Some(old) = tab.title_btn.take() {
                removed.push(View::from(&old));
            }
            if let Some(old) = tab.close_btn.take() {
                removed.push(View::from(&old));
            }
            let mut d = ActionButton::new(Action::ActivateTab(tab.id), tab_bg, tab_hover, tab_press);
            if let Some(btn) =
                label_button_create(Some(&mut d), Some(&CefString::from(label.as_str())))
            {
                btn.set_minimum_size(Some(&Size {
                    width: 142,
                    height: 32,
                }));
                btn.set_maximum_size(Some(&Size {
                    width: 232,
                    height: 32,
                }));
                btn.set_ink_drop_enabled(0);
                View::from(&btn).set_background_color(tab_bg);
                tab.title_btn = Some(btn);
            }
            let close = make_icon_button_custom(
                Action::CloseTab(tab.id),
                Icon::Close,
                if active { RGB_ICON } else { RGB_DIM },
                None,
                24,
                32,
                tab_bg,
                tab_hover,
                tab_press,
            );
            close.set_tooltip_text(Some(&CefString::from("Cerrar pestaña (Ctrl+W)")));
            close.set_accessible_name(Some(&CefString::from(
                format!("Cerrar pestaña {label}").as_str(),
            )));
            tab.close_btn = Some(close);
            tab.title_active = active;
            tab.title_bg = tab_bg;
            tab.favicon_applied = 0;
        }
        if let Some(btn) = &tab.title_btn {
            // ◐ privada · ● activa · ○ despierta · ◌ dormida (paginada a disco) · ★ fijada · ♪ reproduciendo
            let (mark, color) = if tab.incognito {
                ("◐", accent_text)
            } else if tab.sleeping {
                ("◌", TEXT_OFF)
            } else if tab.keep_awake && tab.media_playing {
                ("★♪", TEXT_KEEP)
            } else if tab.keep_awake {
                ("★", TEXT_KEEP)
            } else if tab.media_playing {
                ("♪", TEXT_PLAY)
            } else if active {
                ("●", accent_text)
            } else {
                ("○", TEXT_DIM)
            };
            let shown = format!("{mark} {label}");
            btn.set_text(Some(&CefString::from(shown.as_str())));
            btn.set_enabled_text_colors(color);
            let mut tip = if tab.sleeping {
                format!("{label}\nEn pausa · clic para cargar")
            } else if tab.media_playing && tab.url.is_empty() {
                format!("{label}\nReproduciendo audio/vídeo · no se duerme")
            } else if tab.media_playing {
                format!("{label}\n{}\nReproduciendo audio/vídeo · no se duerme", tab.url)
            } else if tab.url.is_empty() {
                label.clone()
            } else {
                format!("{label}\n{}", tab.url)
            };
            if tab.incognito {
                tip = format!(
                    "Pestaña privada (incógnito) · sin historial ni sesión al cerrar\n{tip}"
                );
            }
            btn.set_tooltip_text(Some(&CefString::from(tip.as_str())));
            let accessible = format!(
                "{}: {}{}",
                if active {
                    "Pestaña activa"
                } else if tab.sleeping {
                    "Pestaña dormida"
                } else {
                    "Pestaña"
                },
                label,
                if tab.incognito { " (privada)" } else { "" }
            );
            btn.set_accessible_name(Some(&CefString::from(accessible.as_str())));
        }
        if let Some(fav) = tab.favicon.clone() {
            if tab.favicon_applied != fav.id {
                if let Some(btn) = &tab.title_btn {
                    apply_favicon(btn, &fav);
                }
                tab.favicon_applied = fav.id;
            }
        }
    }

    if let Some(ui) = st.ui.as_ref() {
        for mut v in removed {
            ui.tabstrip.remove_child_view(Some(&mut v));
        }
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
    let (accent_rgb, accent_text) = crate::page_theme::ui_accent(&st.config);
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
        if bookmarked { accent_rgb } else { RGB_ICON },
    );
    let bookmark_label = if bookmarked {
        "Quitar de marcadores (Ctrl+D)"
    } else {
        "Añadir a marcadores (Ctrl+D)"
    };
    ui.bookmark_btn
        .set_tooltip_text(Some(&CefString::from(bookmark_label)));
    ui.bookmark_btn
        .set_accessible_name(Some(&CefString::from(bookmark_label)));

    let (shields_text, shields_color, shields_rgb, shields_tip) =
        shields_button_state(&st, accent_rgb, accent_text);
    ui.shields_btn.set_text(Some(&CefString::from(
        shields_text.as_str(),
    )));
    ui.shields_btn.set_enabled_text_colors(shields_color);
    apply_icon(&ui.shields_btn, Icon::Shield, shields_rgb);
    ui.shields_btn.set_tooltip_text(Some(&CefString::from(shields_tip.as_str())));
    ui.shields_btn.set_accessible_name(Some(&CefString::from(
        format!("Escudos: {shields_text} (abrir panel del sitio)").as_str(),
    )));
    apply_memory_button(ui, st.sleeps, st.freed_mb);
    let (total_dl, active_dl) = crate::downloads::summary();
    apply_downloads_button(ui, total_dl, active_dl);
}

fn apply_memory_button(ui: &crate::state::NativeUi, sleeps: u32, freed_mb: u64) {
    let text = crate::memory::indicator_text(sleeps, freed_mb);
    let color = if sleeps == 0 { TEXT_DIM } else { TEXT_PLAY };
    let tip = if sleeps == 0 {
        "Memory Saver: ninguna pestaña dormida todavía en esta sesión (clic para Ajustes)"
            .to_string()
    } else {
        format!(
            "Memory Saver: {sleeps} pestaña(s) dormida(s) · ~{freed_mb} MB de RAM estimada liberada en esta sesión\n(estimación por PSS de los renderers cerrados; clic para Ajustes)"
        )
    };
    ui.memory_btn
        .set_text(Some(&CefString::from(text.as_str())));
    ui.memory_btn.set_enabled_text_colors(color);
    ui.memory_btn
        .set_tooltip_text(Some(&CefString::from(tip.as_str())));
    ui.memory_btn.set_accessible_name(Some(&CefString::from(
        format!("Memory Saver: {sleeps} pestañas dormidas, ~{freed_mb} MB liberados (abrir Ajustes)")
            .as_str(),
    )));
}

fn apply_downloads_button(
    ui: &crate::state::NativeUi,
    total: usize,
    active_percent: Option<i32>,
) {
    let text = crate::downloads::indicator_text(total, active_percent);
    let color = if total == 0 {
        TEXT_DIM
    } else if active_percent.is_some() {
        TEXT_PLAY
    } else {
        TEXT_ACTIVE
    };
    ui.downloads_btn
        .set_text(Some(&CefString::from(text.as_str())));
    ui.downloads_btn.set_enabled_text_colors(color);
    ui.downloads_btn
        .set_tooltip_text(Some(&CefString::from(crate::downloads::tooltip_text().as_str())));
    let active_note = active_percent
        .map(|p| format!(", {p}% en curso"))
        .unwrap_or_default();
    ui.downloads_btn.set_accessible_name(Some(&CefString::from(
        format!("Descargas: {total} en esta sesión{active_note} (abrir página de Descargas)")
            .as_str(),
    )));
}

/// Actualiza solo el botón de Descargas (llamado desde los callbacks de CEF).
pub fn refresh_downloads_indicator() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    let (total, active) = crate::downloads::summary();
    apply_downloads_button(ui, total, active);
}

/// Actualiza solo el indicador de RAM liberada (cuando termina la medición tras dormir).
pub fn refresh_memory_indicator() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    apply_memory_button(ui, st.sleeps, st.freed_mb);
}

fn shields_button_state(
    st: &crate::state::AppState,
    accent_rgb: [u8; 3],
    accent_text: u32,
) -> (String, u32, [u8; 3], String) {
    let enabled = st.shields.enabled();
    let site = st
        .active_tab()
        .map(|tab| crate::shields::site_of(&tab.url))
        .unwrap_or_default();
    let site_allowed =
        !site.is_empty() && enabled && !st.shields.enabled_for_site(&site);
    let total = st.shields.total_blocked();
    let site_count = if site.is_empty() {
        0
    } else {
        st.shields.site_stats(&site).total()
    };
    let count = if site.is_empty() { total } else { site_count };
    let text = format!("Escudos · {count}");
    let (color, rgb) = if !enabled {
        (TEXT_OFF, RGB_OFF)
    } else if site_allowed {
        (TEXT_KEEP, RGB_KEEP)
    } else {
        (accent_text, accent_rgb)
    };
    let tip = if site.is_empty() {
        format!(
            "Escudos · {total} bloqueados en total\nClic para abrir el panel de Escudos"
        )
    } else if !enabled {
        format!(
            "Escudos desactivados globalmente\n{site}: {site_count} bloqueados en este sitio\nClic para abrir el panel de Escudos"
        )
    } else if site_allowed {
        format!(
            "Escudos desactivados en {site} (allowlist)\n{total} bloqueados en total\nClic para abrir el panel de Escudos"
        )
    } else {
        format!(
            "Escudos protegiendo {site}\n{site_count} bloqueados en este sitio · {total} en total\nClic para abrir el panel de Escudos"
        )
    };
    (text, color, rgb, tip)
}

/// Actualiza solo el botón de Escudos (contador del sitio activo) sin tocar la barra.
pub fn refresh_shields_button() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    let (accent_rgb, accent_text) = crate::page_theme::ui_accent(&st.config);
    let (text, color, rgb, tip) = shields_button_state(&st, accent_rgb, accent_text);
    ui.shields_btn
        .set_text(Some(&CefString::from(text.as_str())));
    ui.shields_btn.set_enabled_text_colors(color);
    apply_icon(&ui.shields_btn, Icon::Shield, rgb);
    ui.shields_btn
        .set_tooltip_text(Some(&CefString::from(tip.as_str())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_color_blends_accent_and_keeps_alpha() {
        assert_eq!(mix_color(0xFF00_0000, [0xFF, 0x80, 0x00], 0.5), 0xFF80_4000);
        assert_eq!(mix_color(0xFF11_2233, [0x11, 0x22, 0x33], 0.0), 0xFF11_2233);
        assert_eq!(mix_color(0xFF11_2233, [0x11, 0x22, 0x33], 1.0), 0xFF11_2233);
    }
}
