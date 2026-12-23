//! Interfaz nativa en Rust con widgets de CEF Views: barra de pestañas, botones de
//! navegación, barra de direcciones y Escudos / Memory Saver. Sin renderer React, sin
//! HTTP local y sin Message Router: los clics llaman directo a las funciones de `browser`.

use cef::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

use crate::icons::{self, Icon};
use crate::state::{NativeUi, Tab, state};

fn tr(key: &'static str) -> &'static str {
    jupiter_core::i18n::ta(key)
}

fn tf(key: &str, args: &[&str]) -> String {
    jupiter_core::i18n::tfa(key, args)
}

const BG_WINDOW: u32 = 0xFF0F0D0B;
const BG_TABSTRIP: u32 = 0xFF12100D;
const BG_TOOLBAR: u32 = 0xFF191511;
const BG_BOOKMARKS: u32 = 0xFF14110E;
const BG_FIELD: u32 = 0xFF221D18;
const BG_HOVER: u32 = 0xFF2E251E;
const BG_PRESSED: u32 = 0xFF3A2E24;
const BG_TAB_HOVER: u32 = 0xFF1C1814;
const TEXT_BOOKMARK: u32 = 0xFFE9E1D5;
const MAX_BAR_BOOKMARKS: usize = 12;
const TEXT_ACTIVE: u32 = 0xFFFAF4EA;
const TEXT_DIM: u32 = 0xFFA59A8B;
const TEXT_OFF: u32 = 0xFF7E7467;
const TEXT_KEEP: u32 = 0xFFE2B46F;
const TEXT_PLAY: u32 = 0xFF8EC7A4;
const RGB_ICON: [u8; 3] = [0xE9, 0xE1, 0xD5];
const RGB_DIM: [u8; 3] = [0xA5, 0x9A, 0x8B];
const RGB_OFF: [u8; 3] = [0x7E, 0x74, 0x67];
const RGB_KEEP: [u8; 3] = [0xE2, 0xB4, 0x6F];
const SUGGEST_ROW_HEIGHT: i32 = 34;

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
    ToggleShieldsPopup,
    ShieldsToggleSite,
    ShieldsToggleGlobal,
    ShieldsOpenPage,
    ShieldsResetStats,
    ToggleKeepAwake,
    SleepActive,
    CloseTab(u32),
    ActivateTab(u32),
    OpenSettings,
    OpenDownloads,
    OpenAppMenu,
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

// Acción del menú principal (botón ☰) ejecutada en el siguiente ciclo del hilo UI, ya con
// el menú nativo cerrado.
wrap_task! {
    struct DeferredMenuAction {
        command_id: i32,
    }
    impl Task {
        fn execute(&self) {
            run_app_menu_command(self.command_id);
        }
    }
}

const MENU_NEW_TAB: i32 = 1;
const MENU_NEW_PRIVATE: i32 = 2;
const MENU_HISTORY: i32 = 3;
const MENU_BOOKMARKS: i32 = 4;
const MENU_DOWNLOADS: i32 = 5;
const MENU_PASSWORDS: i32 = 6;
const MENU_PROFILES: i32 = 7;
const MENU_SHIELDS: i32 = 8;
const MENU_UPDATES: i32 = 9;
const MENU_FIND: i32 = 10;
const MENU_PRINT: i32 = 11;
const MENU_SETTINGS: i32 = 12;
const MENU_ABOUT: i32 = 13;
const MENU_QUIT: i32 = 14;
const MENU_OPEN_SYSTEM: i32 = 15;

fn add_menu_item(model: &MenuModel, id: i32, key: &str, shortcut: &str) {
    let label = if shortcut.is_empty() {
        jupiter_core::i18n::ta(key).to_string()
    } else {
        format!("{} ({})", jupiter_core::i18n::ta(key), shortcut)
    };
    let text = CefString::from(label.as_str());
    model.add_item(id, Some(&text));
}

fn open_app_menu() {
    close_shields_popup();
    wrap_menu_model_delegate! {
        struct AppMenuDelegate;
        impl MenuModelDelegate {
            fn execute_command(
                &self,
                _menu_model: Option<&mut MenuModel>,
                command_id: i32,
                _event_flags: EventFlags,
            ) {
                let mut task = DeferredMenuAction::new(command_id);
                post_task(ThreadId::UI, Some(&mut task));
            }
        }
    }
    let (window, win_rect) = {
        let st = state().lock().unwrap();
        let Some(window) = st.window.clone() else { return };
        let rect = window.bounds();
        (window, rect)
    };
    let mut delegate = AppMenuDelegate::new();
    let Some(mut model) = menu_model_create(Some(&mut delegate)) else {
        return;
    };
    let sc_private = tr("menu.sc_private");
    let sc_bookmarks = tr("menu.sc_bookmarks");
    add_menu_item(&model, MENU_NEW_TAB, "menu.new_tab", "Ctrl+T");
    add_menu_item(&model, MENU_NEW_PRIVATE, "menu.new_private", sc_private);
    model.add_separator();
    add_menu_item(&model, MENU_HISTORY, "menu.history", "Ctrl+H");
    add_menu_item(&model, MENU_BOOKMARKS, "menu.bookmarks", sc_bookmarks);
    add_menu_item(&model, MENU_DOWNLOADS, "menu.downloads", "");
    add_menu_item(&model, MENU_PASSWORDS, "menu.passwords", "");
    add_menu_item(&model, MENU_PROFILES, "menu.profiles", "");
    add_menu_item(&model, MENU_SHIELDS, "menu.shields", "");
    add_menu_item(&model, MENU_UPDATES, "menu.updates", "");
    model.add_separator();
    add_menu_item(&model, MENU_FIND, "menu.find", "Ctrl+F");
    add_menu_item(&model, MENU_PRINT, "menu.print", "");
    add_menu_item(&model, MENU_OPEN_SYSTEM, "menu.open_system", "");
    model.add_separator();
    add_menu_item(&model, MENU_SETTINGS, "menu.settings", "Ctrl+,");
    add_menu_item(&model, MENU_ABOUT, "menu.about", "");
    add_menu_item(&model, MENU_QUIT, "menu.quit", "");
    // Bajo la barra, alineado con el borde derecho de la ventana (esquina superior derecha
    // del menú anclada a ese punto).
    let pt = Point {
        x: win_rect.x + win_rect.width - 10,
        y: win_rect.y + 86,
    };
    window.show_menu(Some(&mut model), Some(&pt), MenuAnchorPosition::TOPRIGHT);
}

fn run_app_menu_command(command_id: i32) {
    match command_id {
        MENU_NEW_TAB => crate::browser::new_tab(),
        MENU_NEW_PRIVATE => {
            crate::browser::open_private_tab();
        }
        MENU_HISTORY => crate::browser::open_history(),
        MENU_BOOKMARKS => crate::browser::open_bookmarks(),
        MENU_DOWNLOADS => crate::browser::open_downloads(),
        MENU_PASSWORDS => {
            crate::browser::open_tab(crate::passwords::page_url(), true);
        }
        MENU_PROFILES => {
            crate::browser::open_tab(crate::profiles::page_url(), true);
        }
        MENU_SHIELDS => crate::browser::open_shields(),
        MENU_UPDATES => {
            crate::browser::open_tab(crate::update::page_url(), true);
        }
        MENU_FIND => crate::browser::open_find(),
        MENU_PRINT => crate::browser::print_active(),
        MENU_OPEN_SYSTEM => crate::browser::open_active_in_system(),
        MENU_SETTINGS => crate::browser::open_settings(),
        MENU_ABOUT => {
            crate::browser::open_tab(
                "https://github.com/gabrielmolletones19-star/jupiter-rs#readme".to_string(),
                true,
            );
        }
        MENU_QUIT => {
            crate::browser::close_all_browsers();
            crate::engine::backend().quit();
        }
        _ => {}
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
    // ---- Barra de pestañas (42 px), separada de la barra de herramientas ----
    let mut tabs_delegate = BarDelegate::new(38, BG_TABSTRIP);
    let tabstrip = panel_create(Some(&mut tabs_delegate)).expect("panel de pestañas");
    View::from(&tabstrip).set_background_color(BG_TABSTRIP);
    let _ = tabstrip.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 4,
        inside_border_horizontal_spacing: 10,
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
    plus_btn.set_tooltip_text(Some(&CefString::from(tr("nav.new_tab"))));
    plus_btn.set_accessible_name(Some(&CefString::from(tr("nav.new_tab"))));
    {
        let mut v = View::from(&plus_btn);
        tabstrip.add_child_view(Some(&mut v));
    }

    // ---- Barra de herramientas (46 px): iconos fantasma y campo de dirección ----
    let mut bar_delegate = BarDelegate::new(46, BG_TOOLBAR);
    let toolbar = panel_create(Some(&mut bar_delegate)).expect("panel de barra");
    View::from(&toolbar).set_background_color(BG_TOOLBAR);
    let toolbar_layout = toolbar.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 6,
        inside_border_horizontal_spacing: 12,
        inside_border_vertical_spacing: 6,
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
    back_btn.set_tooltip_text(Some(&CefString::from(tr("nav.back_tip"))));
    back_btn.set_accessible_name(Some(&CefString::from(tr("nav.back_name"))));
    let forward_btn = make_icon_button(
        Action::Forward,
        Icon::Forward,
        RGB_ICON,
        Some(RGB_OFF),
        32,
        32,
        BG_TOOLBAR,
    );
    forward_btn.set_tooltip_text(Some(&CefString::from(tr("nav.forward_tip"))));
    forward_btn.set_accessible_name(Some(&CefString::from(tr("nav.forward_name"))));
    let reload_btn = make_icon_button(
        Action::Reload,
        Icon::Reload,
        RGB_ICON,
        None,
        32,
        32,
        BG_TOOLBAR,
    );
    reload_btn.set_tooltip_text(Some(&CefString::from(tr("nav.reload_tip"))));
    reload_btn.set_accessible_name(Some(&CefString::from(tr("nav.reload_name"))));

    let mut addr_delegate = AddressDelegate::new();
    let address = textfield_create(Some(&mut addr_delegate)).expect("campo de direcciones");
    address.set_placeholder_text(Some(&CefString::from(tr("nav.address_placeholder"))));
    address.set_accessible_name(Some(&CefString::from(tr("nav.address_name"))));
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
    bookmark_btn.set_tooltip_text(Some(&CefString::from(tr("nav.bookmark_add"))));
    bookmark_btn.set_accessible_name(Some(&CefString::from(tr("nav.bookmark_add"))));

    let keep_btn = make_icon_button(
        Action::ToggleKeepAwake,
        Icon::Pin,
        RGB_ICON,
        None,
        32,
        32,
        BG_TOOLBAR,
    );
    keep_btn.set_tooltip_text(Some(&CefString::from(tr("nav.keep_awake_tip"))));
    keep_btn.set_accessible_name(Some(&CefString::from(tr("nav.keep_awake_name"))));
    let sleep_btn = make_icon_button(
        Action::SleepActive,
        Icon::Moon,
        RGB_ICON,
        None,
        32,
        32,
        BG_TOOLBAR,
    );
    sleep_btn.set_tooltip_text(Some(&CefString::from(tr("nav.sleep_now_tip"))));
    sleep_btn.set_accessible_name(Some(&CefString::from(tr("nav.sleep_now_name"))));

    let memory_btn = make_button(
        Action::OpenSettings,
        "◌ 0 · ~0 MB",
        120,
        32,
        TEXT_DIM,
        BG_TOOLBAR,
    );
    memory_btn.set_tooltip_text(Some(&CefString::from(tr("nav.memory_tip"))));
    memory_btn.set_accessible_name(Some(&CefString::from(tr("nav.memory_name"))));

    let downloads_btn = make_button(
        Action::OpenDownloads,
        "↓ 0",
        56,
        32,
        TEXT_DIM,
        BG_TOOLBAR,
    );
    downloads_btn.set_tooltip_text(Some(&CefString::from(tr("nav.downloads_tip"))));
    downloads_btn.set_accessible_name(Some(&CefString::from(tr("nav.downloads_name"))));

    let shield_color = state()
        .lock()
        .ok()
        .map(|st| crate::page_theme::ui_accent(&st.config).1)
        .unwrap_or_else(|| {
            crate::page_theme::accent_by_id(crate::page_theme::DEFAULT_ACCENT).u32_text
        });
    let shields_initial = tf("nav.shields_label", &["0"]);
    let shields_btn = make_button(
        Action::ToggleShieldsPopup,
        &shields_initial,
        116,
        32,
        shield_color,
        BG_TOOLBAR,
    );
    apply_icon(&shields_btn, Icon::Shield, RGB_ICON);
    shields_btn.set_tooltip_text(Some(&CefString::from(tr("nav.shields_tip"))));
    shields_btn.set_accessible_name(Some(&CefString::from(tr("nav.shields_name"))));

    // Botón de menú principal (☰), al estilo del menú hamburguesa de Brave/Chrome.
    let menu_btn = make_icon_button(
        Action::OpenAppMenu,
        Icon::Menu,
        RGB_ICON,
        None,
        32,
        32,
        BG_TOOLBAR,
    );
    menu_btn.set_tooltip_text(Some(&CefString::from(tr("menu.button_tip"))));
    menu_btn.set_accessible_name(Some(&CefString::from(tr("menu.button_name"))));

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
        View::from(&menu_btn),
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
    find_input.set_placeholder_text(Some(&CefString::from(tr("nav.find_placeholder"))));
    find_input.set_accessible_name(Some(&CefString::from(tr("nav.find_name"))));
    View::from(&find_input).set_background_color(BG_FIELD);
    find_input.apply_text_color(TEXT_ACTIVE, None);
    let find_label = make_button(Action::Noop, "", 76, 28, TEXT_DIM, BG_TABSTRIP);
    // El contador de resultados es texto informativo, no un control: fuera del orden de Tab.
    View::from(&find_label).set_focusable(0);
    find_label.set_accessible_name(Some(&CefString::from(tr("nav.find_results_name"))));
    let find_prev_btn = make_button(Action::FindPrev, "‹", 30, 28, TEXT_ACTIVE, BG_TABSTRIP);
    find_prev_btn.set_tooltip_text(Some(&CefString::from(tr("nav.find_prev"))));
    find_prev_btn.set_accessible_name(Some(&CefString::from(tr("nav.find_prev"))));
    let find_next_btn = make_button(Action::FindNext, "›", 30, 28, TEXT_ACTIVE, BG_TABSTRIP);
    find_next_btn.set_tooltip_text(Some(&CefString::from(tr("nav.find_next"))));
    find_next_btn.set_accessible_name(Some(&CefString::from(tr("nav.find_next"))));
    let find_close_btn = make_icon_button(
        Action::CloseFind,
        Icon::Close,
        RGB_DIM,
        None,
        28,
        28,
        BG_TOOLBAR,
    );
    find_close_btn.set_tooltip_text(Some(&CefString::from(tr("nav.find_close"))));
    find_close_btn.set_accessible_name(Some(&CefString::from(tr("nav.find_close"))));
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
    // Ocultar también cada control hijo: con solo ocultar el panel, el campo de texto
    // seguía apareciendo en el árbol UIA como «Buscar en la página».
    for child in [
        View::from(&find_input),
        View::from(&find_label),
        View::from(&find_prev_btn),
        View::from(&find_next_btn),
        View::from(&find_close_btn),
    ] {
        child.set_visible(0);
    }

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
    // Línea divisoria de 1 px entre las pestañas y la barra de URL.
    let mut line_delegate = BarDelegate::new(1, 0xFF2A221C);
    let divider_panel = panel_create(Some(&mut line_delegate));
    if let Some(line) = &divider_panel {
        View::from(line).set_background_color(0xFF2A221C);
        let mut v = View::from(line);
        window.add_child_view(Some(&mut v));
    }
    {
        let mut v = View::from(&toolbar);
        window.add_child_view(Some(&mut v));
    }
    // La barra de búsqueda no se añade hasta que se abre (Ctrl+F): así sus controles
    // ocultos no existen en el árbol UIA ni pueden recibir foco antes de tiempo.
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
            divider: divider_panel,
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
            menu_btn,
            shields_popup: None,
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
    if !matches!(
        action,
        Action::ToggleShieldsPopup
            | Action::ShieldsToggleSite
            | Action::ShieldsToggleGlobal
            | Action::ShieldsOpenPage
            | Action::ShieldsResetStats
    ) {
        close_shields_popup();
    }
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
        Action::ToggleShieldsPopup => toggle_shields_popup(),
        Action::ShieldsToggleSite => {
            let site = active_shields_site();
            if !site.is_empty() {
                close_shields_popup();
                let _ = crate::shields_page::handle_action(&format!(
                    "https://jupiter.invalid/shields?site_toggle=1&site={site}"
                ));
                open_shields_popup();
            }
        }
        Action::ShieldsToggleGlobal => {
            let enabled = state()
                .lock()
                .ok()
                .map(|st| st.config.shields_enabled)
                .unwrap_or(true);
            let site = active_shields_site();
            close_shields_popup();
            let _ = crate::shields_page::handle_action(&format!(
                "https://jupiter.invalid/shields?global={}&site={site}",
                if enabled { 0 } else { 1 }
            ));
            open_shields_popup();
        }
        Action::ShieldsOpenPage => {
            close_shields_popup();
            crate::browser::open_shields();
        }
        Action::ShieldsResetStats => {
            let site = active_shields_site();
            close_shields_popup();
            let _ = crate::shields_page::handle_action(&format!(
                "https://jupiter.invalid/shields?reset_stats=1&site={site}"
            ));
            open_shields_popup();
        }
        Action::ToggleKeepAwake => crate::browser::toggle_keep_awake_active(),
        Action::SleepActive => crate::browser::sleep_active(),
        Action::CloseTab(id) => {
            crate::browser::close_tab(id);
            crate::browser::ensure_tab();
        }
        Action::ActivateTab(id) => crate::browser::activate_tab(id),
        Action::OpenSettings => crate::browser::open_settings(),
        Action::OpenDownloads => crate::browser::open_downloads(),
        Action::OpenAppMenu => open_app_menu(),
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

/// Nombre accesible de una sugerencia del autocompletado (puro: idioma explícito).
fn suggestion_accessible_name(
    lang: jupiter_core::i18n::Lang,
    title: &str,
    url: &str,
    bookmark: bool,
    selected: bool,
) -> String {
    let key = match (bookmark, selected) {
        (true, true) => "nav.suggestion_bookmark_selected",
        (true, false) => "nav.suggestion_bookmark",
        (false, true) => "nav.suggestion_selected",
        (false, false) => "nav.suggestion_name",
    };
    jupiter_core::i18n::tf(lang, key, &[title, url])
}

/// Título visible para una sugerencia (título del historial/marcador o URL compacta).
fn suggestion_title(title: &str, url: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        shorten_url(url)
    } else {
        title.to_string()
    }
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
    let lang = jupiter_core::i18n::active();
    let rows: Vec<(usize, String, String, String, bool)> = ui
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
            (i, label, s.url.clone(), suggestion_title(&s.title, &s.url), s.bookmark)
        })
        .collect();
    for (i, label, url, title, bookmark) in rows {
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
        let name = suggestion_accessible_name(lang, &title, &url, bookmark, false);
        btn.set_accessible_name(Some(&CefString::from(name.as_str())));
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
    let lang = jupiter_core::i18n::active();
    for (i, btn) in ui.suggest_buttons.iter().enumerate() {
        let selected = i == next;
        btn.set_enabled_text_colors(if selected { accent_text } else { TEXT_BOOKMARK });
        if let Some(s) = ui.suggestions.get(i) {
            let title = suggestion_title(&s.title, &s.url);
            let name = suggestion_accessible_name(lang, &title, &s.url, s.bookmark, selected);
            btn.set_accessible_name(Some(&CefString::from(name.as_str())));
        }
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

/// Índice de la barra de búsqueda en la ventana: debajo de la toolbar (pestañas, divisor,
/// toolbar) y encima de sugerencias/marcadores/contenido web.
const FIND_BAR_INDEX: i32 = 3;

/// Muestra u oculta la barra de búsqueda en página. Al ocultarla se quita de la ventana
/// (no solo `set_visible`): CEF seguía exponiendo el campo de texto oculto en UIA.
fn set_find_bar_visible(window: Option<&Window>, ui: &NativeUi, show: bool) {
    let bar = View::from(&ui.find_bar);
    let attached = bar.parent_view().is_some();
    if show && !attached {
        if let Some(window) = window {
            let mut v = View::from(&ui.find_bar);
            window.add_child_view_at(Some(&mut v), FIND_BAR_INDEX);
        }
    } else if !show && attached {
        if let Some(window) = window {
            let mut v = View::from(&ui.find_bar);
            window.remove_child_view(Some(&mut v));
        }
    }
    let flag = if show { 1 } else { 0 };
    for view in [
        View::from(&ui.find_bar),
        View::from(&ui.find_input),
        View::from(&ui.find_label),
        View::from(&ui.find_prev_btn),
        View::from(&ui.find_next_btn),
        View::from(&ui.find_close_btn),
    ] {
        view.set_visible(flag);
    }
    View::from(&ui.find_bar).invalidate_layout();
    if let Some(window) = window {
        if show {
            // Recién adjunta a la ventana: forzar layout para que el campo tenga bounds
            // antes de pedirle el foco (si no, el foco se queda en la página).
            window.layout();
        } else {
            window.invalidate_layout();
        }
    }
}

/// Muestra la barrita de búsqueda en página y enfoca su campo.
pub fn show_find_bar() {
    {
        let st = state().lock().unwrap();
        let window = st.window.clone();
        let Some(ui) = st.ui.as_ref() else { return };
        set_find_bar_visible(window.as_ref(), ui, true);
        View::from(&ui.find_input).request_focus();
        ui.find_input.select_all(0);
    }
    refresh_find_label();
}

/// Oculta la barrita de búsqueda en página.
pub fn hide_find_bar() {
    let st = state().lock().unwrap();
    let window = st.window.clone();
    let Some(ui) = st.ui.as_ref() else { return };
    set_find_bar_visible(window.as_ref(), ui, false);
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
        tr("nav.find_results_name").to_string()
    } else {
        tf("nav.find_results", &[&text])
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
            tf("nav.bookmark_chip", &[&title]).as_str(),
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
            btn.set_tooltip_text(Some(&CefString::from(tr("nav.bookmarks_all"))));
            btn.set_accessible_name(Some(&CefString::from(tr("nav.bookmarks_all"))));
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

/// Entra o sale de pantalla completa HTML (vídeo de YouTube, etc.): oculta las barras
/// nativas y pone la ventana en pantalla completa para que el `BrowserView` ocupe todo.
/// Al salir restaura la UI y deja que la barra de marcadores decida su visibilidad.
pub fn set_web_fullscreen(fullscreen: bool) {
    close_shields_popup();
    let window = {
        let mut st = state().lock().unwrap();
        if st.web_fullscreen == fullscreen {
            return;
        }
        st.web_fullscreen = fullscreen;
        let show = if fullscreen { 0 } else { 1 };
        if let Some(ui) = st.ui.as_ref() {
            for view in [View::from(&ui.tabstrip), View::from(&ui.toolbar)] {
                view.set_visible(show);
            }
            if let Some(line) = &ui.divider {
                View::from(line).set_visible(show);
            }
            if fullscreen {
                set_find_bar_visible(st.window.as_ref(), ui, false);
            }
            View::from(&ui.suggest_panel).set_visible(0);
            if fullscreen {
                View::from(&ui.bookmarks_bar).set_visible(0);
                for btn in &ui.bookmark_bar_buttons {
                    View::from(btn).set_visible(0);
                }
            }
        }
        st.window.clone()
    };
    if let Some(window) = window {
        window.set_fullscreen(if fullscreen { 1 } else { 0 });
        window.invalidate_layout();
    }
    if !fullscreen {
        refresh_bookmarks_bar();
    }
}

const SHIELDS_POPUP_WIDTH: i32 = 344;
const POPUP_BORDER: u32 = 0xFF3A2F26;
const POPUP_BG: u32 = 0xFF1B1713;
const POPUP_CARD: u32 = 0xFF231E19;
const POPUP_BTN: u32 = 0xFF2E251E;
const POPUP_LINK: u32 = 0xFFC8B8A6;

wrap_panel_delegate! {
    struct PopupDelegate {
        width: i32,
        height: Arc<AtomicI32>,
        color: u32,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: self.width,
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

fn make_popup_label(
    text: &str,
    height: i32,
    color: u32,
    font: &str,
    bg: u32,
    align: HorizontalAlignment,
) -> LabelButton {
    let mut delegate = ActionButton::new(Action::Noop, bg, bg, bg);
    let btn = label_button_create(Some(&mut delegate), Some(&CefString::from(text)))
        .expect("label_button_create");
    btn.set_minimum_size(Some(&Size {
        width: 0,
        height,
    }));
    btn.set_maximum_size(Some(&Size {
        width: 4000,
        height,
    }));
    btn.set_ink_drop_enabled(0);
    btn.set_horizontal_alignment(align);
    btn.set_font_list(Some(&CefString::from(font)));
    btn.set_enabled_text_colors(color);
    View::from(&btn).set_background_color(bg);
    // Etiqueta informativa: no debe entrar en el orden de Tab ni leerse como botón pulsable.
    View::from(&btn).set_focusable(0);
    btn
}

fn make_popup_icon(icon: Icon, size: i32, rgb: [u8; 3], bg: u32) -> LabelButton {
    let mut delegate = ActionButton::new(Action::Noop, bg, bg, bg);
    let btn = label_button_create(Some(&mut delegate), Some(&CefString::from("")))
        .expect("label_button_create");
    btn.set_minimum_size(Some(&Size {
        width: size,
        height: size,
    }));
    btn.set_maximum_size(Some(&Size {
        width: size,
        height: size,
    }));
    btn.set_ink_drop_enabled(0);
    View::from(&btn).set_background_color(bg);
    // Icono decorativo del popup: fuera del orden de Tab.
    View::from(&btn).set_focusable(0);
    apply_icon(&btn, icon, rgb);
    btn
}

fn make_popup_button(
    action: Action,
    text: &str,
    color: u32,
    bg: u32,
    hover: u32,
    height: i32,
    font: &str,
) -> LabelButton {
    let mut delegate = ActionButton::new(action, bg, hover, BG_PRESSED);
    let btn = label_button_create(Some(&mut delegate), Some(&CefString::from(text)))
        .expect("label_button_create");
    btn.set_minimum_size(Some(&Size {
        width: 0,
        height,
    }));
    btn.set_maximum_size(Some(&Size {
        width: 4000,
        height,
    }));
    btn.set_ink_drop_enabled(0);
    btn.set_horizontal_alignment(HorizontalAlignment::CENTER);
    btn.set_font_list(Some(&CefString::from(font)));
    btn.set_enabled_text_colors(color);
    View::from(&btn).set_background_color(bg);
    btn
}

fn shields_category_key(label: &str) -> &'static str {
    match label {
        "Scripts" => "shields.cat_scripts",
        "Imágenes" => "shields.cat_images",
        "XHR/fetch" => "shields.cat_xhr",
        "Subframes" => "shields.cat_subframes",
        "Estilos" => "shields.cat_styles",
        "Media" => "shields.cat_media",
        "Fuentes" => "shields.cat_fonts",
        _ => "shields.cat_other",
    }
}

fn active_shields_site() -> String {
    state()
        .lock()
        .ok()
        .and_then(|st| {
            st.active_tab()
                .map(|tab| crate::shields::site_of(&tab.url))
        })
        .unwrap_or_default()
}

/// Cierra el popup de Escudos si está abierto. Devuelve `true` si lo cerró.
pub fn close_shields_popup_if_open() -> bool {
    let mut st = state().lock().unwrap();
    if let Some(ui) = st.ui.as_mut()
        && let Some(controller) = ui.shields_popup.take()
    {
        controller.destroy();
        return true;
    }
    false
}

/// Cierra el popup de Escudos si está abierto.
pub fn close_shields_popup() {
    let _ = close_shields_popup_if_open();
}

/// Cierra el popup de Escudos al pulsar Esc y devuelve el foco al botón Escudos.
pub fn close_shields_popup_on_escape() -> bool {
    if !close_shields_popup_if_open() {
        return false;
    }
    let btn = state()
        .lock()
        .ok()
        .and_then(|st| st.ui.as_ref().map(|ui| ui.shields_btn.clone()));
    if let Some(btn) = btn {
        View::from(&btn).request_focus();
    }
    true
}

/// Abre/cierra el popup nativo de Escudos bajo el botón de la barra.
pub fn toggle_shields_popup() {
    if !close_shields_popup_if_open() {
        open_shields_popup();
    }
}

fn add_stat_row(card: &Panel, name: &str, count: &str) {
    let mut delegate = BarDelegate::new(16, POPUP_CARD);
    let Some(row) = panel_create(Some(&mut delegate)) else {
        return;
    };
    View::from(&row).set_background_color(POPUP_CARD);
    let _ = row.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 1,
        cross_axis_alignment: AxisAlignment::CENTER,
        between_child_spacing: 4,
        ..Default::default()
    }));
    let name_btn = make_popup_label(
        name,
        16,
        TEXT_DIM,
        "Segoe UI, 11px",
        POPUP_CARD,
        HorizontalAlignment::LEFT,
    );
    name_btn.set_minimum_size(Some(&Size {
        width: 246,
        height: 16,
    }));
    name_btn.set_maximum_size(Some(&Size {
        width: 246,
        height: 16,
    }));
    let count_btn = make_popup_label(
        count,
        16,
        TEXT_ACTIVE,
        "Segoe UI Semibold, 11px",
        POPUP_CARD,
        HorizontalAlignment::RIGHT,
    );
    count_btn.set_minimum_size(Some(&Size {
        width: 36,
        height: 16,
    }));
    count_btn.set_maximum_size(Some(&Size {
        width: 36,
        height: 16,
    }));
    let mut nv = View::from(&name_btn);
    row.add_child_view(Some(&mut nv));
    let mut cv = View::from(&count_btn);
    row.add_child_view(Some(&mut cv));
    let mut rv = View::from(&row);
    card.add_child_view(Some(&mut rv));
}

/// Muestra un popup nativo (overlay) con el resumen de Escudos del sitio activo y acciones
/// para activar/desactivar en el sitio o globalmente, abrir la página completa y reiniciar
/// contadores.
pub fn open_shields_popup() {
    close_shields_popup();
    let Some(window) = state().lock().ok().and_then(|st| st.window.clone()) else {
        return;
    };
    let (cfg, site_norm, total, site_stats, site_allowed, enabled) = {
        let Ok(st) = state().lock() else { return };
        let site_norm = st
            .active_tab()
            .map(|tab| crate::shields::site_of(&tab.url))
            .unwrap_or_default();
        let site_allowed = !site_norm.is_empty() && st.shields.is_allowlisted(&site_norm);
        (
            st.config.clone(),
            site_norm.clone(),
            st.shields.total_stats(),
            st.shields.site_stats(&site_norm),
            site_allowed,
            st.shields.enabled(),
        )
    };
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { jupiter_core::i18n::t(lang, key) };
    let (accent_rgb, accent_text) = crate::page_theme::ui_accent(&cfg);
    let height = Arc::new(AtomicI32::new(320));
    let mut outer_delegate = PopupDelegate::new(SHIELDS_POPUP_WIDTH, height.clone(), POPUP_BORDER);
    let Some(outer) = panel_create(Some(&mut outer_delegate)) else {
        return;
    };
    View::from(&outer).set_background_color(POPUP_BORDER);
    let outer_layout = outer.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 0,
        cross_axis_alignment: AxisAlignment::STRETCH,
        between_child_spacing: 0,
        inside_border_horizontal_spacing: 1,
        inside_border_vertical_spacing: 1,
        ..Default::default()
    }));

    let inner_height = Arc::new(AtomicI32::new(300));
    let mut inner_delegate = PopupDelegate::new(0, inner_height.clone(), POPUP_BG);
    let Some(inner) = panel_create(Some(&mut inner_delegate)) else {
        return;
    };
    View::from(&inner).set_background_color(POPUP_BG);
    let _ = inner.set_to_box_layout(Some(&BoxLayoutSettings {
        horizontal: 0,
        cross_axis_alignment: AxisAlignment::STRETCH,
        between_child_spacing: 6,
        inside_border_horizontal_spacing: 14,
        inside_border_vertical_spacing: 12,
        ..Default::default()
    }));
    let mut inner_view = View::from(&inner);
    outer.add_child_view(Some(&mut inner_view));
    if let Some(layout) = outer_layout {
        layout.set_flex_for_view(Some(&mut inner_view), 1);
    }

    let mut content_height = 0i32;
    let mut child_count = 0i32;
    // Primer control accionable del popup: recibe el foco al abrirlo para que el lector
    // de pantalla y el teclado entren directamente en el panel.
    let mut focus_target: Option<View> = None;

    // Cabecera: icono escudo + título.
    let mut header_delegate = BarDelegate::new(22, POPUP_BG);
    if let Some(header) = panel_create(Some(&mut header_delegate)) {
        View::from(&header).set_background_color(POPUP_BG);
        let header_layout = header.set_to_box_layout(Some(&BoxLayoutSettings {
            horizontal: 1,
            cross_axis_alignment: AxisAlignment::CENTER,
            between_child_spacing: 6,
            ..Default::default()
        }));
        let icon = make_popup_icon(Icon::Shield, 16, accent_rgb, POPUP_BG);
        let title = make_popup_label(
            tr("shields.title"),
            22,
            TEXT_ACTIVE,
            "Segoe UI Semibold, 13px",
            POPUP_BG,
            HorizontalAlignment::LEFT,
        );
        let mut iv = View::from(&icon);
        header.add_child_view(Some(&mut iv));
        let mut tv = View::from(&title);
        header.add_child_view(Some(&mut tv));
        if let Some(layout) = header_layout {
            layout.set_flex_for_view(Some(&mut View::from(&title)), 1);
        }
        let mut hv = View::from(&header);
        inner.add_child_view(Some(&mut hv));
        content_height += 22;
        child_count += 1;
    }

    if site_norm.is_empty() {
        let label = make_popup_label(
            tr("shields.no_site_active"),
            18,
            TEXT_DIM,
            "Segoe UI, 11px",
            POPUP_BG,
            HorizontalAlignment::LEFT,
        );
        let mut v = View::from(&label);
        inner.add_child_view(Some(&mut v));
        content_height += 18;
        child_count += 1;
    } else {
        let (status_key, status_color) = if !enabled {
            ("shields.disabled", TEXT_OFF)
        } else if site_allowed {
            ("shields.allowlisted", TEXT_KEEP)
        } else {
            ("shields.protected", accent_text)
        };
        let mut site_delegate = BarDelegate::new(34, POPUP_BG);
        if let Some(site_block) = panel_create(Some(&mut site_delegate)) {
            View::from(&site_block).set_background_color(POPUP_BG);
            let _ = site_block.set_to_box_layout(Some(&BoxLayoutSettings {
                horizontal: 0,
                cross_axis_alignment: AxisAlignment::STRETCH,
                between_child_spacing: 1,
                ..Default::default()
            }));
            let domain = make_popup_label(
                &truncate(&site_norm, 40),
                18,
                TEXT_ACTIVE,
                "Segoe UI Semibold, 14px",
                POPUP_BG,
                HorizontalAlignment::LEFT,
            );
            let status = make_popup_label(
                tr(status_key),
                13,
                status_color,
                "Segoe UI Semibold, 11px",
                POPUP_BG,
                HorizontalAlignment::LEFT,
            );
            let mut dv = View::from(&domain);
            site_block.add_child_view(Some(&mut dv));
            let mut sv = View::from(&status);
            site_block.add_child_view(Some(&mut sv));
            let mut bv = View::from(&site_block);
            inner.add_child_view(Some(&mut bv));
            content_height += 34;
            child_count += 1;
        }

        let breakdown = site_stats.breakdown();
        let rows = breakdown.len().max(1) as i32;
        let stats_card_height = 16 + 24 + 16 * rows + 2 * rows;
        let mut card_delegate =
            PopupDelegate::new(0, Arc::new(AtomicI32::new(stats_card_height)), POPUP_CARD);
        if let Some(card) = panel_create(Some(&mut card_delegate)) {
            View::from(&card).set_background_color(POPUP_CARD);
            let _ = card.set_to_box_layout(Some(&BoxLayoutSettings {
                horizontal: 0,
                cross_axis_alignment: AxisAlignment::STRETCH,
                between_child_spacing: 2,
                inside_border_horizontal_spacing: 10,
                inside_border_vertical_spacing: 8,
                ..Default::default()
            }));
            let mut big_row_delegate = BarDelegate::new(24, POPUP_CARD);
            if let Some(big_row) = panel_create(Some(&mut big_row_delegate)) {
                View::from(&big_row).set_background_color(POPUP_CARD);
                let big_layout = big_row.set_to_box_layout(Some(&BoxLayoutSettings {
                    horizontal: 1,
                    cross_axis_alignment: AxisAlignment::CENTER,
                    between_child_spacing: 8,
                    ..Default::default()
                }));
                let big = make_popup_label(
                    &site_stats.total().to_string(),
                    24,
                    TEXT_ACTIVE,
                    "Segoe UI Semibold, 18px",
                    POPUP_CARD,
                    HorizontalAlignment::LEFT,
                );
                big.set_minimum_size(Some(&Size {
                    width: 44,
                    height: 24,
                }));
                big.set_maximum_size(Some(&Size {
                    width: 44,
                    height: 24,
                }));
                let caption = make_popup_label(
                    tr("shields.blocked_on_site"),
                    24,
                    TEXT_DIM,
                    "Segoe UI, 11px",
                    POPUP_CARD,
                    HorizontalAlignment::LEFT,
                );
                let mut bv = View::from(&big);
                big_row.add_child_view(Some(&mut bv));
                let mut cv = View::from(&caption);
                big_row.add_child_view(Some(&mut cv));
                if let Some(layout) = big_layout {
                    layout.set_flex_for_view(Some(&mut View::from(&caption)), 1);
                }
                let mut brv = View::from(&big_row);
                card.add_child_view(Some(&mut brv));
            }
            if breakdown.is_empty() {
                add_stat_row(&card, tr("shields.site_empty"), "");
            } else {
                for (label, count) in breakdown {
                    add_stat_row(
                        &card,
                        tr(shields_category_key(label)),
                        &count.to_string(),
                    );
                }
            }
            let mut card_view = View::from(&card);
            inner.add_child_view(Some(&mut card_view));
            content_height += stats_card_height;
            child_count += 1;
        }
    }

    // Resumen global.
    let global_state = if enabled {
        tr("shields.enabled")
    } else {
        tr("shields.disabled_plural")
    };
    let global_text = format!(
        "{} {} · {}",
        total.total(),
        tr("shields.blocked_total"),
        global_state
    );
    let global_label = make_popup_label(
        &global_text,
        14,
        TEXT_DIM,
        "Segoe UI, 11px",
        POPUP_BG,
        HorizontalAlignment::LEFT,
    );
    let mut gv = View::from(&global_label);
    inner.add_child_view(Some(&mut gv));
    content_height += 14;
    child_count += 1;

    // Botón principal del sitio.
    if !site_norm.is_empty() && enabled {
        let (text, color) = if site_allowed {
            (tr("shields.activate_site"), accent_text)
        } else {
            (tr("shields.deactivate_site"), TEXT_KEEP)
        };
        let btn = make_popup_button(
            Action::ShieldsToggleSite,
            text,
            color,
            POPUP_BTN,
            BG_HOVER,
            28,
            "Segoe UI Semibold, 11px",
        );
        btn.set_accessible_name(Some(&CefString::from(text)));
        focus_target = Some(View::from(&btn));
        let mut v = View::from(&btn);
        inner.add_child_view(Some(&mut v));
        content_height += 28;
        child_count += 1;
    }

    // Fila de acciones secundarias: global + reiniciar.
    let mut row_delegate = BarDelegate::new(24, POPUP_BG);
    if let Some(row) = panel_create(Some(&mut row_delegate)) {
        View::from(&row).set_background_color(POPUP_BG);
        let row_layout = row.set_to_box_layout(Some(&BoxLayoutSettings {
            horizontal: 1,
            cross_axis_alignment: AxisAlignment::CENTER,
            between_child_spacing: 4,
            ..Default::default()
        }));
        let global_btn = make_popup_button(
            Action::ShieldsToggleGlobal,
            if enabled {
                tr("shields.popup_global_on")
            } else {
                tr("shields.popup_global_off")
            },
            POPUP_LINK,
            POPUP_BG,
            BG_HOVER,
            24,
            "Segoe UI, 11px",
        );
        let reset_btn = make_popup_button(
            Action::ShieldsResetStats,
            tr("shields.reset_stats"),
            POPUP_LINK,
            POPUP_BG,
            BG_HOVER,
            24,
            "Segoe UI, 11px",
        );
        global_btn.set_accessible_name(Some(&CefString::from(if enabled {
            tr("shields.popup_global_on")
        } else {
            tr("shields.popup_global_off")
        })));
        reset_btn.set_accessible_name(Some(&CefString::from(tr("shields.reset_stats"))));
        if focus_target.is_none() {
            focus_target = Some(View::from(&global_btn));
        }
        let mut gbv = View::from(&global_btn);
        row.add_child_view(Some(&mut gbv));
        let mut rbv = View::from(&reset_btn);
        row.add_child_view(Some(&mut rbv));
        if let Some(layout) = row_layout {
            layout.set_flex_for_view(Some(&mut View::from(&global_btn)), 1);
            layout.set_flex_for_view(Some(&mut View::from(&reset_btn)), 1);
        }
        let mut rv = View::from(&row);
        inner.add_child_view(Some(&mut rv));
        content_height += 24;
        child_count += 1;
    }

    // Enlace a la página completa.
    let open_btn = make_popup_button(
        Action::ShieldsOpenPage,
        tr("shields.open_page"),
        accent_text,
        POPUP_BG,
        BG_HOVER,
        24,
        "Segoe UI, 11px",
    );
    open_btn.set_accessible_name(Some(&CefString::from(tr("shields.open_page"))));
    if focus_target.is_none() {
        focus_target = Some(View::from(&open_btn));
    }
    let mut ov = View::from(&open_btn);
    inner.add_child_view(Some(&mut ov));
    content_height += 24;
    child_count += 1;

    let inner_used = content_height + 6 * (child_count.saturating_sub(1));
    let total_height = inner_used + 24 + 2;
    inner_height.store(inner_used + 24, Ordering::Relaxed);
    height.store(total_height, Ordering::Relaxed);

    let mut outer_view = View::from(&outer);
    let Some(controller) = window.add_overlay_view(
        Some(&mut outer_view),
        DockingMode::CUSTOM,
        1,
    ) else {
        return;
    };
    let win_rect = window.bounds();
    let x = (win_rect.width - SHIELDS_POPUP_WIDTH - 12).max(8);
    controller.set_bounds(Some(&Rect {
        x,
        y: 86,
        width: SHIELDS_POPUP_WIDTH,
        height: total_height,
    }));
    controller.set_visible(1);
    if let Ok(mut st) = state().lock()
        && let Some(ui) = st.ui.as_mut()
    {
        ui.shields_popup = Some(controller);
    }
    if let Some(target) = focus_target {
        target.request_focus();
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
    // Compara con el título de nueva pestaña en cualquier idioma para que al cambiar
    // de idioma una pestaña de inicio ya abierta siga mostrando el nombre traducido.
    let is_new_tab = title.is_empty()
        || title == "about:blank"
        || jupiter_core::i18n::LANGUAGES.iter().any(|l| {
            title == jupiter_core::i18n::t(*l, "nav.tab_new")
                || title == jupiter_core::i18n::t(*l, "nav.tab_new_private")
        });
    if is_new_tab {
        if tab.incognito {
            tr("nav.tab_new_private").to_string()
        } else {
            tr("nav.tab_new").to_string()
        }
    } else {
        truncate(title, 24)
    }
}

/// Nombre accesible de una pestaña: `<estado>: <título><sufijo privada>` (puro).
fn tab_accessible_name(state_label: &str, title: &str, private_suffix: &str) -> String {
    format!("{state_label}: {title}{private_suffix}")
}

/// Crea/actualiza los botones de cada pestaña y los reordena en la barra.
pub fn refresh_tabs() {
    let mut st = state().lock().unwrap();
    if st.ui.is_none() {
        return;
    }
    let active_id = st.active_id;
    let (accent_rgb, accent_text) = crate::page_theme::ui_accent(&st.config);
    let active_bg = mix_color(0xFF1C1814, accent_rgb, 0.20);
    let active_hover = mix_color(active_bg, [0xFF, 0xF7, 0xEC], 0.07);
    let active_press = mix_color(active_bg, [0xFF, 0xF7, 0xEC], 0.14);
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
            close.set_tooltip_text(Some(&CefString::from(tr("nav.tab_close_tip"))));
            close.set_accessible_name(Some(&CefString::from(
                tf("nav.tab_close_name", &[&label]).as_str(),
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
                format!("{label}\n{}", tr("nav.tab_paused_tip"))
            } else if tab.media_playing && tab.url.is_empty() {
                format!("{label}\n{}", tr("nav.tab_media_tip"))
            } else if tab.media_playing {
                format!("{label}\n{}\n{}", tab.url, tr("nav.tab_media_tip"))
            } else if tab.url.is_empty() {
                label.clone()
            } else {
                format!("{label}\n{}", tab.url)
            };
            if tab.incognito {
                tip = format!("{}\n{tip}", tr("nav.tab_private_tip"));
            }
            btn.set_tooltip_text(Some(&CefString::from(tip.as_str())));
            let accessible = tab_accessible_name(
                if active {
                    tr("nav.tab_active")
                } else if tab.sleeping {
                    tr("nav.tab_sleeping")
                } else {
                    tr("nav.tab_plain")
                },
                &label,
                if tab.incognito {
                    tr("nav.tab_private_suffix")
                } else {
                    ""
                },
            );
            btn.set_accessible_name(Some(&CefString::from(accessible.as_str())));
            if let Some(close) = &tab.close_btn {
                close.set_tooltip_text(Some(&CefString::from(tr("nav.tab_close_tip"))));
                close.set_accessible_name(Some(&CefString::from(
                    tf("nav.tab_close_name", &[&label]).as_str(),
                )));
            }
        }
        if let Some(fav) = tab.favicon.clone()
            && tab.favicon_applied != fav.id {
                if let Some(btn) = &tab.title_btn {
                    apply_favicon(btn, &fav);
                }
                tab.favicon_applied = fav.id;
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
        tr("nav.bookmark_remove")
    } else {
        tr("nav.bookmark_add")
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
        tf("nav.shields_state", &[&shields_text]).as_str(),
    )));
    apply_memory_button(ui, &st.config.status_buttons, st.sleeps, st.freed_mb);
    let (total_dl, active_dl) = crate::downloads::summary();
    apply_downloads_button(ui, &st.config.status_buttons, total_dl, active_dl);
}

fn status_btn_show(mode: &str, active: bool) -> bool {
    match mode {
        "always" => true,
        "never" => false,
        _ => active,
    }
}

fn set_btn_visible(ui: &crate::state::NativeUi, btn: &LabelButton, show: bool) {
    let view = View::from(btn);
    if (view.is_visible() != 0) != show {
        view.set_visible(if show { 1 } else { 0 });
        // Un botón oculto no debe quedar en el recorrido de foco ni en el árbol accesible.
        view.set_focusable(if show { 1 } else { 0 });
        ui.toolbar.layout();
        View::from(&ui.toolbar).invalidate_layout();
    }
}

fn apply_memory_button(
    ui: &crate::state::NativeUi,
    mode: &str,
    sleeps: u32,
    freed_mb: u64,
) {
    set_btn_visible(
        ui,
        &ui.memory_btn,
        status_btn_show(mode, sleeps > 0 || freed_mb > 0),
    );
    let text = crate::memory::indicator_text(sleeps, freed_mb);
    let color = if sleeps == 0 { TEXT_DIM } else { TEXT_PLAY };
    let sleeps_s = sleeps.to_string();
    let freed_s = freed_mb.to_string();
    let tip = if sleeps == 0 {
        tr("nav.memory_tip_none").to_string()
    } else {
        tf("nav.memory_tip_some", &[&sleeps_s, &freed_s])
    };
    ui.memory_btn
        .set_text(Some(&CefString::from(text.as_str())));
    ui.memory_btn.set_enabled_text_colors(color);
    ui.memory_btn
        .set_tooltip_text(Some(&CefString::from(tip.as_str())));
    ui.memory_btn.set_accessible_name(Some(&CefString::from(
        tf("nav.memory_name_n", &[&sleeps_s, &freed_s]).as_str(),
    )));
}

fn apply_downloads_button(
    ui: &crate::state::NativeUi,
    mode: &str,
    total: usize,
    active_percent: Option<i32>,
) {
    set_btn_visible(
        ui,
        &ui.downloads_btn,
        status_btn_show(mode, total > 0 || active_percent.is_some()),
    );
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
        .map(|p| tf("nav.downloads_active_note", &[&p.to_string()]))
        .unwrap_or_default();
    ui.downloads_btn.set_accessible_name(Some(&CefString::from(
        tf(
            "nav.downloads_name_n",
            &[&total.to_string(), &active_note],
        )
        .as_str(),
    )));
}

/// Actualiza solo el botón de Descargas (llamado desde los callbacks de CEF).
pub fn refresh_downloads_indicator() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    let (total, active) = crate::downloads::summary();
    apply_downloads_button(ui, &st.config.status_buttons, total, active);
}

/// Actualiza solo el indicador de RAM liberada (cuando termina la medición tras dormir).
pub fn refresh_memory_indicator() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    apply_memory_button(ui, &st.config.status_buttons, st.sleeps, st.freed_mb);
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
    let text = tf("nav.shields_label", &[&count.to_string()]);
    let (color, rgb) = if !enabled {
        (TEXT_OFF, RGB_OFF)
    } else if site_allowed {
        (TEXT_KEEP, RGB_KEEP)
    } else {
        (accent_text, accent_rgb)
    };
    let tip = if site.is_empty() {
        tf("nav.shields_tip_total", &[&total.to_string()])
    } else if !enabled {
        tf(
            "nav.shields_tip_disabled",
            &[&site, &site_count.to_string()],
        )
    } else if site_allowed {
        tf("nav.shields_tip_allowed", &[&site, &total.to_string()])
    } else {
        tf(
            "nav.shields_tip_protecting",
            &[&site, &site_count.to_string(), &total.to_string()],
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
    ui.shields_btn.set_accessible_name(Some(&CefString::from(
        tf("nav.shields_state", &[&text]).as_str(),
    )));
}

/// Reaplica los textos fijos de la barra nativa cuando cambia el idioma de la interfaz.
/// Los textos dinámicos (pestañas, Escudos, Memory Saver, Descargas, marcadores) se
/// refrescan con `refresh_all()` después.
pub fn refresh_language() {
    let st = state().lock().unwrap();
    let Some(ui) = st.ui.as_ref() else { return };
    ui.plus_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.new_tab"))));
    ui.plus_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.new_tab"))));
    ui.back_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.back_tip"))));
    ui.back_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.back_name"))));
    ui.forward_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.forward_tip"))));
    ui.forward_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.forward_name"))));
    ui.reload_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.reload_tip"))));
    ui.reload_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.reload_name"))));
    ui.address
        .set_placeholder_text(Some(&CefString::from(tr("nav.address_placeholder"))));
    ui.address
        .set_accessible_name(Some(&CefString::from(tr("nav.address_name"))));
    ui.keep_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.keep_awake_tip"))));
    ui.keep_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.keep_awake_name"))));
    ui.sleep_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.sleep_now_tip"))));
    ui.sleep_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.sleep_now_name"))));
    ui.menu_btn
        .set_tooltip_text(Some(&CefString::from(tr("menu.button_tip"))));
    ui.menu_btn
        .set_accessible_name(Some(&CefString::from(tr("menu.button_name"))));
    ui.find_input
        .set_placeholder_text(Some(&CefString::from(tr("nav.find_placeholder"))));
    ui.find_input
        .set_accessible_name(Some(&CefString::from(tr("nav.find_name"))));
    ui.find_prev_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.find_prev"))));
    ui.find_prev_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.find_prev"))));
    ui.find_next_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.find_next"))));
    ui.find_next_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.find_next"))));
    ui.find_close_btn
        .set_tooltip_text(Some(&CefString::from(tr("nav.find_close"))));
    ui.find_close_btn
        .set_accessible_name(Some(&CefString::from(tr("nav.find_close"))));
    drop(st);
    refresh_find_label();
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

    #[test]
    fn status_buttons_visibility_modes() {
        assert!(!status_btn_show("auto", false));
        assert!(status_btn_show("auto", true));
        assert!(status_btn_show("always", false));
        assert!(!status_btn_show("never", true));
        assert!(!status_btn_show("desconocido", false));
    }

    #[test]
    fn tab_accessible_name_combines_state_title_and_privacy() {
        assert_eq!(
            tab_accessible_name("Pestaña activa", "GitHub", ""),
            "Pestaña activa: GitHub"
        );
        assert_eq!(
            tab_accessible_name("Pestaña dormida", "example.com", ""),
            "Pestaña dormida: example.com"
        );
        assert_eq!(
            tab_accessible_name("Pestaña activa", "Nueva pestaña privada", " (privada)"),
            "Pestaña activa: Nueva pestaña privada (privada)"
        );
    }

    #[test]
    fn suggestion_accessible_name_marks_bookmark_and_selection() {
        let es = jupiter_core::i18n::spanish();
        let en = jupiter_core::i18n::english();
        let plain = suggestion_accessible_name(es, "Rust", "https://rust-lang.org", false, false);
        assert_eq!(plain, "Sugerencia: Rust — https://rust-lang.org");
        assert!(plain.contains("Rust") && plain.contains("https://rust-lang.org"));
        let selected =
            suggestion_accessible_name(es, "Rust", "https://rust-lang.org", false, true);
        assert!(selected.starts_with("Sugerencia seleccionada:"));
        let bookmark =
            suggestion_accessible_name(en, "Docs", "https://docs.rs", true, false);
        assert_eq!(bookmark, "Suggested bookmark: Docs — https://docs.rs");
        let bookmark_sel =
            suggestion_accessible_name(en, "Docs", "https://docs.rs", true, true);
        assert!(bookmark_sel.starts_with("Selected bookmark:"));
        assert_eq!(
            suggestion_title("  ", "https://www.example.com/"),
            "example.com"
        );
        assert_eq!(suggestion_title("  Rust  ", "https://rust-lang.org"), "Rust");
    }
}
