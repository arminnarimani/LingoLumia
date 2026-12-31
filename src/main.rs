#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod capture;
mod settings;
mod dictionary_update;

use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    sync::{atomic::{AtomicIsize, Ordering}, Mutex, OnceLock},
    time::Instant,
};
use windows::{
    core::{create_instance, w, PCWSTR, PWSTR},
    Win32::{
        Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD},
        System::Ole::OleFlushClipboard,
        UI::Input::KeyboardAndMouse::{EnableWindow, RegisterHotKey, TrackMouseEvent, UnregisterHotKey, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, TME_LEAVE, TRACKMOUSEEVENT, VK_SPACE},
        UI::Shell::{Shell_NotifyIconW, ShellExecuteW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW},
        UI::Controls::{DRAWITEMSTRUCT, SetWindowTheme, TTTOOLINFOW, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TOOLTIPS_CLASSW, TTS_ALWAYSTIP},
        UI::WindowsAndMessaging::{*, HCURSOR, HMENU},
    },
};

const FLOAT_CLASS: windows::core::PCWSTR = w!("LingoLumiaFloatingWindow");
const SELECTION_ICON_CLASS: windows::core::PCWSTR = w!("LingoLumiaSelectionAction");
const SEARCH_CLASS: windows::core::PCWSTR = w!("LingoLumiaSearchWindow");
const POPUP_CLASS: windows::core::PCWSTR = w!("LingoLumiaTranslationPopup");
const SETTINGS_CLASS: windows::core::PCWSTR = w!("LingoLumiaSettingsWindow");
const SEARCH_INPUT: usize = 101;
const SEARCH_BUTTON: usize = 102;
const SETTINGS_BUTTON: usize = 103;
const SEARCH_RESULT: usize = 104;
const SEARCH_COPY: usize = 106;
const SEARCH_HOTKEY_LABEL: usize = 107;
const MAIN_LOGO: usize = 108;
const CHECK_UPDATES_BUTTON: usize = 201;
const SETTINGS_SIZE: usize = 202;
const SETTINGS_OPACITY: usize = 203;
const SETTINGS_COLOR: usize = 204;
const SETTINGS_FONT: usize = 205;
const SETTINGS_SAVE: usize = 206;
const SETTINGS_STATUS: usize = 207;
const SETTINGS_HOTKEY: usize = 208;
const SETTINGS_TEXT_COLOR: usize = 209;
const SETTINGS_BACKGROUND: usize = 210;
const SETTINGS_THEME: usize = 211;
const SETTINGS_STYLE: usize = 212;
const SETTINGS_SHAPE: usize = 213;
const SETTINGS_STARTUP: usize = 214;
const SETTINGS_EN_FA: usize = 215;
const SETTINGS_FA_EN: usize = 216;
const SETTINGS_ABOUT: usize = 217;
const SETTINGS_FONT_SIZE: usize = 218;
const SETTINGS_GENERAL_LABEL: usize = 219;
const SETTINGS_APPEARANCE_LABEL: usize = 220;
const SETTINGS_TAB_GENERAL: usize = 230;
const SETTINGS_TAB_APPEARANCE: usize = 231;
const SETTINGS_TAB_ABOUT: usize = 232;
const SETTINGS_SITE_LINK: usize = 233;
const SETTINGS_GENERAL_HOTKEY_LABEL: usize = 3001;
const SETTINGS_GENERAL_CAPTURE_LABEL: usize = 3002;
const SETTINGS_APPEARANCE_SIZE_LABEL: usize = 3101;
const SETTINGS_APPEARANCE_COLOR_LABEL: usize = 3102;
const SETTINGS_APPEARANCE_FONT_LABEL: usize = 3103;
const SETTINGS_APPEARANCE_THEME_LABEL: usize = 3104;
const SETTINGS_APPEARANCE_STYLE_LABEL: usize = 3105;
const SETTINGS_APPEARANCE_SHAPE_LABEL: usize = 3106;
const SETTINGS_ABOUT_VERSION_LABEL: usize = 3201;
const SETTINGS_ABOUT_CREATOR_LABEL: usize = 3202;
const SETTINGS_ABOUT_DICTIONARY_LABEL: usize = 3203;
const SETTINGS_WORD_SIZE: usize = 234;
const SETTINGS_PRIMARY_SIZE: usize = 235;
const SETTINGS_SECONDARY_SIZE: usize = 236;
const SETTINGS_DETAILS_SIZE: usize = 237;
const SETTINGS_SHOW_PRONUNCIATION: usize = 238;
const SETTINGS_SHOW_EXAMPLE: usize = 239;
const SETTINGS_APPEARANCE_DETAILS_LABEL: usize = 3108;
const SETTINGS_APPEARANCE_FONTS_LABEL: usize = 3109;
const SETTINGS_WORD_SIZE_LABEL: usize = 3110;
const SETTINGS_PRIMARY_SIZE_LABEL: usize = 3111;
const SETTINGS_SECONDARY_SIZE_LABEL: usize = 3112;
const SETTINGS_DETAILS_SIZE_LABEL: usize = 3113;
static SETTINGS_TAB_CURRENT: AtomicIsize = AtomicIsize::new(SETTINGS_TAB_GENERAL as isize);
const TRANSLATE_HOTKEY: i32 = 301;
const SELECTION_TIMER: usize = 401;
const WM_TRAY_CALLBACK: u32 = WM_APP + 41;
const WM_DICTIONARY_UPDATE_DONE: u32 = WM_APP + 42;
const TRAY_OPEN: usize = 501;
const TRAY_EXIT: usize = 502;
const SELECTION_GRACE_MS: u128 = 1800;
const WM_MOUSELEAVE_LOCAL: u32 = 0x02A3;
const SS_LEFT: WINDOW_STYLE = WINDOW_STYLE(0);
const SS_RIGHT_LOCAL: WINDOW_STYLE = WINDOW_STYLE(2);
const SS_CENTER_LOCAL: WINDOW_STYLE = WINDOW_STYLE(1);
const SS_ICON_LOCAL: WINDOW_STYLE = WINDOW_STYLE(3);
const BS_PUSHBUTTON: WINDOW_STYLE = WINDOW_STYLE(11);
const BS_AUTOCHECKBOX_LOCAL: WINDOW_STYLE = WINDOW_STYLE(3);
const CBS_DROPDOWNLIST_LOCAL: WINDOW_STYLE = WINDOW_STYLE(3);
const ES_AUTOHSCROLL: WINDOW_STYLE = WINDOW_STYLE(128);
const ES_RIGHT_LOCAL: WINDOW_STYLE = WINDOW_STYLE(2);
const ES_MULTILINE_LOCAL: WINDOW_STYLE = WINDOW_STYLE(4);
const ES_AUTOVSCROLL_LOCAL: WINDOW_STYLE = WINDOW_STYLE(64);
const ES_READONLY_LOCAL: WINDOW_STYLE = WINDOW_STYLE(2048);
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
static SETTINGS: OnceLock<Mutex<settings::Settings>> = OnceLock::new();
static UI_FONT: AtomicIsize = AtomicIsize::new(0);
static EDIT_BRUSH: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_SEARCH: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_POPUP: AtomicIsize = AtomicIsize::new(0);
static HOTKEY_MODS: AtomicIsize = AtomicIsize::new(0);
static HOTKEY_KEY: AtomicIsize = AtomicIsize::new(0);
static APP_ICON: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_FLOAT: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_SELECTION_ICON: AtomicIsize = AtomicIsize::new(0);
static SELECTION_BOUNDS: OnceLock<Mutex<Option<RECT>>> = OnceLock::new();
thread_local! {
    static UI_AUTOMATION: RefCell<Option<windows::Win32::UI::Accessibility::IUIAutomation>> = const { RefCell::new(None) };
    static ACTIVE_SELECTION: RefCell<Option<(String, Instant)>> = const { RefCell::new(None) };
    static DRAG: RefCell<Option<DragState>> = const { RefCell::new(None) };
    static HOVERED: Cell<bool> = const { Cell::new(false) };
}

struct DragState { cursor_x: i32, cursor_y: i32, offset_x: i32, offset_y: i32 }

fn main() -> windows::core::Result<()> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let _com = ComApartment::initialize().ok();
        if _com.is_some() {
            if let Ok(automation) = create_instance::<windows::Win32::UI::Accessibility::IUIAutomation>(
                &windows::Win32::UI::Accessibility::CUIAutomation,
            ) {
                UI_AUTOMATION.with(|slot| *slot.borrow_mut() = Some(automation));
            }
        }
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let data_dir = base.join("LingoLumia");
        match database::ensure_database(&data_dir) {
            Ok(_) => { let _ = DATA_DIR.set(data_dir.clone()); }
            Err(error) => {
                let message = wide(&format!("ساخت دیتابیس محلی ناموفق بود: {error}"));
                let _ = MessageBoxW(None, PCWSTR(message.as_ptr()), w!("LingoLumia"), MB_ICONERROR | MB_OK);
                return Ok(());
            }
        }
        if let Err(error) = database::ensure_dictionary_version(
            &data_dir,
            include_bytes!("../data/English-Persian.v3.1.tsv"),
            "v3.1.0",
        ) {
            let message = wide(&format!("واژه‌نامهٔ کامل بارگذاری نشد؛ نسخهٔ نمونه فعال می‌ماند.\n{error}"));
            let _ = MessageBoxW(None, PCWSTR(message.as_ptr()), w!("LingoLumia"), MB_ICONWARNING | MB_OK);
        }
        if dictionary_update::should_check_automatically(&data_dir) {
            dictionary_update::mark_check_attempt(&data_dir);
            let update_dir = data_dir.clone();
            std::thread::spawn(move || { let _ = dictionary_update::check_latest_and_update(&update_dir); });
        }
        let config = settings::Settings::load(&data_dir);
        let _ = SETTINGS.set(Mutex::new(config.clone()));
        sync_startup(config.startup);
        UI_FONT.store(create_ui_font(&config.font, config.font_size).0 as isize, Ordering::Relaxed);
        let colors = resolved_colors(&config);
        EDIT_BRUSH.store(CreateSolidBrush(COLORREF(to_colorref(colors.1))).0 as isize, Ordering::Relaxed);

        let cursor = LoadCursorW(None, IDC_ARROW)?;
        APP_ICON.store(create_logo_icon().0 as isize, Ordering::Relaxed);
        register_class(instance, cursor, FLOAT_CLASS, Some(float_proc));
        register_class(instance, cursor, SELECTION_ICON_CLASS, Some(selection_icon_proc));
        register_class(instance, cursor, SEARCH_CLASS, Some(search_proc_ui));
        register_class(instance, cursor, POPUP_CLASS, Some(translation_popup_proc));
        register_class(instance, cursor, SETTINGS_CLASS, Some(settings_proc_ui));
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            FLOAT_CLASS, w!("LingoLumia"), WS_POPUP,
            config.x, config.y, config.size, config.size, None, None, Some(instance), None,
        )?;
        ACTIVE_FLOAT.store(hwnd.0 as isize, Ordering::Relaxed);
        add_tray_icon(hwnd);
        set_badge_opacity(hwnd, false);
        let _ = SetTimer(Some(hwnd), SELECTION_TIMER, 260, None);
        let (mods, key) = parse_hotkey(&config.hotkey).unwrap_or((MOD_CONTROL | MOD_SHIFT, VK_SPACE.0 as u32));
        HOTKEY_MODS.store(mods.0 as isize, Ordering::Relaxed);
        HOTKEY_KEY.store(key as isize, Ordering::Relaxed);
        let hotkey_ready = RegisterHotKey(Some(hwnd), TRANSLATE_HOTKEY, mods | MOD_NOREPEAT, key).is_ok();
        if !hotkey_ready {
            let message = wide("میانبر Ctrl+Shift+Space در دسترس نیست؛ آیکون شناور و ورودی دستی همچنان قابل استفاده‌اند.");
            let _ = MessageBoxW(Some(hwnd), PCWSTR(message.as_ptr()), w!("LingoLumia"), MB_ICONINFORMATION | MB_OK);
        }
        apply_glass(hwnd);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        open_main_window(hwnd);

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).into() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        if hotkey_ready { let _ = UnregisterHotKey(Some(hwnd), TRANSLATE_HOTKEY); }
    }
    Ok(())
}

unsafe fn register_class(
    instance: HINSTANCE,
    cursor: HCURSOR,
    name: PCWSTR,
    proc: WNDPROC,
) {
    RegisterClassW(&WNDCLASSW {
        hCursor: cursor, hInstance: instance, hIcon: HICON(APP_ICON.load(Ordering::Relaxed) as *mut _),
        lpszClassName: name, lpfnWndProc: proc,
        style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS, ..Default::default()
    });
}

fn create_logo_icon() -> HICON {
    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        LoadIconW(Some(instance.into()), PCWSTR(1 as *const u16))
            .unwrap_or_else(|_| LoadIconW(None, IDI_APPLICATION).unwrap_or_default())
    }
}

unsafe fn add_tray_icon(hwnd: HWND) {
    let mut data = NOTIFYICONDATAW::default();
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = WM_TRAY_CALLBACK;
    data.hIcon = HICON(APP_ICON.load(Ordering::Relaxed) as *mut _);
    let tip = wide("LingoLumia - ترجمهٔ انتخاب‌شده");
    let count = tip.len().min(data.szTip.len());
    data.szTip[..count].copy_from_slice(&tip[..count]);
    let _ = Shell_NotifyIconW(NIM_ADD, &data);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let mut data = NOTIFYICONDATAW::default();
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    let icon = HICON(APP_ICON.swap(0, Ordering::Relaxed) as *mut _);
    if !icon.0.is_null() { let _ = DestroyIcon(icon); }
}

unsafe fn show_tray_menu(hwnd: HWND) {
    let Ok(menu) = CreatePopupMenu() else { return; };
    let _ = AppendMenuW(menu, MF_STRING, TRAY_OPEN, w!("باز کردن LingoLumia"));
    let _ = AppendMenuW(menu, MF_STRING, TRAY_EXIT, w!("خروج کامل"));
    let mut cursor = POINT::default();
    let _ = GetCursorPos(&mut cursor);
    let _ = SetForegroundWindow(hwnd);
    let command = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
        cursor.x, cursor.y, Some(0), hwnd, None).0 as usize;
    let _ = DestroyMenu(menu);
    match command {
        TRAY_OPEN => open_main_window(hwnd),
        TRAY_EXIT => { let _ = DestroyWindow(hwnd); },
        _ => {}
    }
}

unsafe extern "system" fn float_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => { paint_badge(hwnd); LRESULT(0) }
        WM_LBUTTONDOWN => {
            let mut cursor = POINT::default();
            let mut rect = RECT::default();
            if GetCursorPos(&mut cursor).is_ok() && GetWindowRect(hwnd, &mut rect).is_ok() {
                DRAG.with(|state| *state.borrow_mut() = Some(DragState {
                    cursor_x: cursor.x, cursor_y: cursor.y,
                    offset_x: cursor.x - rect.left, offset_y: cursor.y - rect.top,
                }));
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let first_enter = HOVERED.with(|hover| !hover.replace(true));
            if first_enter {
                let mut tracking = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: u32::MAX,
                };
                let _ = TrackMouseEvent(&mut tracking);
                set_badge_opacity(hwnd, cached_selection().is_some());
            }
            let dragging = DRAG.with(|state| state.borrow().is_some());
            if dragging {
                let mut cursor = POINT::default();
                if GetCursorPos(&mut cursor).is_ok() {
                    DRAG.with(|state| {
                        if let Some(drag) = state.borrow().as_ref() {
                            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), cursor.x - drag.offset_x,
                                cursor.y - drag.offset_y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
                        }
                    });
                }
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE_LOCAL => {
            HOVERED.with(|hover| hover.set(false));
            set_badge_opacity(hwnd, cached_selection().is_some());
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let drag = DRAG.with(|state| state.borrow_mut().take());
            let mut cursor = POINT::default();
            let _ = GetCursorPos(&mut cursor);
            if let Some(drag) = drag {
                if (cursor.x - drag.cursor_x).abs() > 4 || (cursor.y - drag.cursor_y).abs() > 4 {
                    persist_badge_position(hwnd);
                } else {
                    open_translation_popup_for_selection(hwnd);
                }
            } else {
                open_translation_popup_for_selection(hwnd);
            }
            LRESULT(0)
        }
        WM_HOTKEY if wparam.0 == TRANSLATE_HOTKEY as usize => {
            match read_selection_for_action(hwnd) {
                Ok(text) => {
                    cache_selection(&text);
                    open_translation_popup(hwnd, &text);
                }
                Err(error) => open_main_window_with_message(hwnd, error.message()),
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == SELECTION_TIMER => {
            refresh_selection_state(hwnd);
            LRESULT(0)
        }
        WM_TRAY_CALLBACK if lparam.0 as u32 == WM_LBUTTONUP || lparam.0 as u32 == WM_LBUTTONDBLCLK => {
            open_main_window(hwnd);
            LRESULT(0)
        }
        WM_TRAY_CALLBACK if lparam.0 as u32 == WM_RBUTTONUP => { show_tray_menu(hwnd); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_DESTROY => { let _ = OleFlushClipboard(); remove_tray_icon(hwnd); PostQuitMessage(0); LRESULT(0) }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn selection_icon_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => { paint_badge(hwnd); LRESULT(0) }
        WM_LBUTTONUP => { open_translation_popup_for_selection(hwnd); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_NCDESTROY => {
            if ACTIVE_SELECTION_ICON.load(Ordering::Relaxed) == hwnd.0 as isize { ACTIVE_SELECTION_ICON.store(0, Ordering::Relaxed); }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn search_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_CREATE => {
            add_control(hwnd, w!("STATIC"), w!("LingoLumia  |  \u{062c}\u{0633}\u{062a}\u{062c}\u{0648}\u{06cc} \u{0622}\u{0641}\u{0644}\u{0627}\u{06cc}\u{0646}"), 18, 14, 385, 26, 0, SS_LEFT);
            add_control(hwnd, w!("EDIT"), w!(""), 18, 48, 270, 30, SEARCH_INPUT, ES_AUTOHSCROLL | WS_BORDER);
            add_control(hwnd, w!("BUTTON"), w!("\u{062a}\u{0631}\u{062c}\u{0645}\u{0647}"), 300, 48, 100, 30, SEARCH_BUTTON, BS_PUSHBUTTON);
            add_control(hwnd, w!("BUTTON"), w!("\u{062a}\u{0646}\u{0638}\u{06cc}\u{0645}\u{0627}\u{062a}"), 18, 88, 100, 28, SETTINGS_BUTTON, BS_PUSHBUTTON);
            add_control(hwnd, w!("STATIC"), w!("\u{0645}\u{06cc}\u{0627}\u{0646}\u{0628}\u{0631}: Ctrl+Shift+Space"), 132, 91, 250, 24, 0, SS_LEFT);
            add_control(hwnd, w!("STATIC"), w!("کلمه یا متن را وارد کنید."), 18, 128, 430, 230, SEARCH_RESULT, SS_LEFT);
            LRESULT(0)
        }
        WM_COMMAND => {
            match wparam.0 & 0xffff { SEARCH_BUTTON => run_search(hwnd), SETTINGS_BUTTON => open_settings(hwnd), _ => {} }
            LRESULT(0)
        }
        WM_CLOSE => { let _ = DestroyWindow(hwnd); LRESULT(0) }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn search_proc_ui(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_CREATE => {
            let config = current_settings();
            let logo = add_control(hwnd, w!("STATIC"), w!(""), 24, 17, 34, 34, MAIN_LOGO, SS_ICON_LOCAL);
            let _ = SendMessageW(logo, 0x0172, Some(WPARAM(1)), Some(LPARAM(APP_ICON.load(Ordering::Relaxed))));
            add_control(hwnd, w!("STATIC"), w!("LingoLumia  |  جست‌وجوی آفلاین"), 64, 20, 360, 30, 0, SS_LEFT);
            add_control(hwnd, w!("BUTTON"), w!("⚙"), 438, 16, 36, 34, SETTINGS_BUTTON, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 26, 62, 326, 36, SEARCH_INPUT, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("ترجمه"), 366, 62, 108, 36, SEARCH_BUTTON, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("کپی نتیجه"), 26, 111, 112, 32, SEARCH_COPY, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!(""), 150, 116, 320, 24, SEARCH_HOTKEY_LABEL, SS_RIGHT_LOCAL);
            set_control_text(hwnd, SEARCH_HOTKEY_LABEL, &format!("میانبر: {}", config.hotkey));
            add_control(hwnd, w!("STATIC"), w!("یک واژه را وارد کن یا متنی را انتخاب کن؛ ترجمه با واژه‌نامهٔ محلی انجام می‌شود."), 26, 158, 448, 218, SEARCH_RESULT, SS_RIGHT_LOCAL);
            LRESULT(0)
        }
        WM_COMMAND => {
            match wparam.0 & 0xffff {
                SEARCH_BUTTON => run_search(hwnd),
                SETTINGS_BUTTON => open_settings(hwnd),
                SEARCH_COPY => copy_result_to_clipboard(hwnd),
                _ => {}
            }
            LRESULT(0)
        }
        WM_DRAWITEM => { draw_button(lparam); LRESULT(1) }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN => control_color(message, wparam),
        WM_ERASEBKGND => paint_window_background(wparam),
        WM_SIZE => {
            let width = (lparam.0 as u32 & 0xffff) as i32;
            let height = ((lparam.0 as u32 >> 16) & 0xffff) as i32;
            if width > 0 && height > 0 {
                if let Ok(button) = GetDlgItem(Some(hwnd), SETTINGS_BUTTON as i32) { let _ = MoveWindow(button, width - 68, 16, 42, 36, true); }
                if let Ok(logo) = GetDlgItem(Some(hwnd), MAIN_LOGO as i32) { let _ = MoveWindow(logo, 24, 17, 34, 34, true); }
                if let Ok(input) = GetDlgItem(Some(hwnd), SEARCH_INPUT as i32) { let _ = MoveWindow(input, 26, 62, (width - 176).max(180), 38, true); }
                if let Ok(button) = GetDlgItem(Some(hwnd), SEARCH_BUTTON as i32) { let _ = MoveWindow(button, width - 132, 62, 106, 38, true); }
                if let Ok(button) = GetDlgItem(Some(hwnd), SEARCH_COPY as i32) { let _ = MoveWindow(button, 26, 112, 126, 34, true); }
                if let Ok(label) = GetDlgItem(Some(hwnd), SEARCH_HOTKEY_LABEL as i32) { let _ = MoveWindow(label, 168, 116, width - 194, 26, true); }
                if let Ok(result) = GetDlgItem(Some(hwnd), SEARCH_RESULT as i32) { let _ = MoveWindow(result, 26, 160, width - 52, (height - 190).max(100), true); }
            }
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            if lparam.0 != 0 {
                let limits = &mut *(lparam.0 as *mut MINMAXINFO);
                limits.ptMinTrackSize.x = 520;
                limits.ptMinTrackSize.y = 390;
            }
            LRESULT(0)
        }
        WM_CLOSE => { let _ = DestroyWindow(hwnd); LRESULT(0) }
        WM_NCDESTROY => {
            if ACTIVE_SEARCH.load(Ordering::Relaxed) == hwnd.0 as isize { ACTIVE_SEARCH.store(0, Ordering::Relaxed); }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn settings_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_CREATE => {
            add_control(hwnd, w!("STATIC"), w!("LingoLumia  |  \u{062a}\u{0646}\u{0638}\u{06cc}\u{0645}\u{0627}\u{062a}"), 18, 14, 385, 28, 0, SS_LEFT);
            add_control(hwnd, w!("STATIC"), w!("\u{0641}\u{0631}\u{0647}\u{0646}\u{06af} \u{0622}\u{0641}\u{0644}\u{0627}\u{06cc}\u{0646} \u{0641}\u{0639}\u{0627}\u{0644} \u{0627}\u{0633}\u{062a}."), 18, 54, 390, 28, 0, SS_LEFT);
            add_control(hwnd, w!("STATIC"), w!("\u{0646}\u{0633}\u{062e}\u{0647}: 1  |  \u{0648}\u{0627}\u{0698}\u{0647}\u{200c}\u{0647}\u{0627}\u{06cc} \u{0646}\u{0645}\u{0648}\u{0646}\u{0647}: 20"), 18, 86, 390, 28, 0, SS_LEFT);
            add_control(hwnd, w!("STATIC"), w!("بررسی آنلاین پس از تعیین مخزن انتشارِ ثابت و مورداعتماد فعال می‌شود."), 18, 124, 390, 76, 0, SS_LEFT);
            add_control(hwnd, w!("BUTTON"), w!("\u{0628}\u{0631}\u{0631}\u{0633}\u{06cc} \u{0628}\u{0647}\u{200c}\u{0631}\u{0648}\u{0632}\u{0631}\u{0633}\u{0627}\u{0646}\u{06cc}"), 18, 218, 180, 32, CHECK_UPDATES_BUTTON, BS_PUSHBUTTON);
            LRESULT(0)
        }
        WM_COMMAND if (wparam.0 & 0xffff) == CHECK_UPDATES_BUTTON => {
            let message = wide("نشانی مخزن انتشارِ مورداعتماد هنوز برای این نسخه تنظیم نشده است.");
            let _ = MessageBoxW(Some(hwnd), PCWSTR(message.as_ptr()), w!("LingoLumia"), MB_ICONINFORMATION | MB_OK);
            LRESULT(0)
        }
        WM_CLOSE => { let _ = DestroyWindow(hwnd); LRESULT(0) }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn settings_proc_ui(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_CREATE => {
            add_control(hwnd, w!("STATIC"), w!("LingoLumia  |  تنظیمات"), 30, 18, 520, 32, 0, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("BUTTON"), w!("عمومی"), 30, 62, 185, 42, SETTINGS_TAB_GENERAL, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("ظاهر"), 227, 62, 185, 42, SETTINGS_TAB_APPEARANCE, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("درباره"), 424, 62, 185, 42, SETTINGS_TAB_ABOUT, BS_PUSHBUTTON | WS_TABSTOP);

            add_control(hwnd, w!("STATIC"), w!("میانبر سراسری"), 300, 136, 245, 28, SETTINGS_GENERAL_HOTKEY_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("EDIT"), w!(""), 45, 132, 215, 34, SETTINGS_HOTKEY, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("اجرای خودکار با ورود به ویندوز"), 280, 194, 265, 34, SETTINGS_STARTUP, BS_AUTOCHECKBOX_LOCAL | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("ترجمهٔ انگلیسی به فارسی"), 280, 248, 265, 34, SETTINGS_EN_FA, BS_AUTOCHECKBOX_LOCAL | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("ترجمهٔ فارسی به انگلیسی"), 280, 294, 265, 34, SETTINGS_FA_EN, BS_AUTOCHECKBOX_LOCAL | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!("برای ترجمه، متن را انتخاب کن و میانبر را بزن؛ مقدار پیش‌فرض Ctrl+Shift+Space است."), 45, 368, 500, 52, SETTINGS_GENERAL_CAPTURE_LABEL, SS_RIGHT_LOCAL);

            add_control(hwnd, w!("STATIC"), w!("اندازهٔ نشان و شفافیت (%)"), 335, 132, 270, 28, SETTINGS_APPEARANCE_SIZE_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("EDIT"), w!(""), 45, 128, 88, 34, SETTINGS_SIZE, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 145, 128, 88, 34, SETTINGS_OPACITY, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!("رنگ تأکید، متن و پس‌زمینه (#RRGGBB)"), 335, 182, 270, 28, SETTINGS_APPEARANCE_COLOR_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("EDIT"), w!(""), 45, 178, 88, 34, SETTINGS_COLOR, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 145, 178, 88, 34, SETTINGS_TEXT_COLOR, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 245, 178, 88, 34, SETTINGS_BACKGROUND, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!("فونت و اندازهٔ پایه"), 335, 232, 270, 28, SETTINGS_APPEARANCE_FONT_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("EDIT"), w!(""), 45, 228, 155, 34, SETTINGS_FONT, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 210, 228, 80, 34, SETTINGS_FONT_SIZE, ES_AUTOHSCROLL | ES_RIGHT_LOCAL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!("پوسته"), 335, 286, 270, 28, SETTINGS_APPEARANCE_THEME_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("COMBOBOX"), w!(""), 45, 282, 245, 40, SETTINGS_THEME, CBS_DROPDOWNLIST_LOCAL | WS_VSCROLL | WS_TABSTOP | WS_BORDER);
            add_control(hwnd, w!("STATIC"), w!("مدل پنجره"), 335, 340, 270, 28, SETTINGS_APPEARANCE_STYLE_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("COMBOBOX"), w!(""), 45, 336, 245, 40, SETTINGS_STYLE, CBS_DROPDOWNLIST_LOCAL | WS_VSCROLL | WS_TABSTOP | WS_BORDER);
            add_control(hwnd, w!("STATIC"), w!("شکل آیکون شناور"), 335, 394, 270, 28, SETTINGS_APPEARANCE_SHAPE_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("COMBOBOX"), w!(""), 45, 390, 245, 40, SETTINGS_SHAPE, CBS_DROPDOWNLIST_LOCAL | WS_VSCROLL | WS_TABSTOP | WS_BORDER);
            add_control(hwnd, w!("STATIC"), w!("نمایش و اندازهٔ متن پنجرهٔ ترجمه"), 45, 444, 560, 28, SETTINGS_APPEARANCE_DETAILS_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("BUTTON"), w!("نمایش تلفظ"), 340, 478, 265, 34, SETTINGS_SHOW_PRONUNCIATION, BS_AUTOCHECKBOX_LOCAL | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("نمایش مثال"), 340, 518, 265, 34, SETTINGS_SHOW_EXAMPLE, BS_AUTOCHECKBOX_LOCAL | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!("اندازهٔ قلم: واژه، ترجمهٔ اصلی، ترجمه‌های بیشتر، جزئیات"), 45, 558, 560, 28, SETTINGS_APPEARANCE_FONTS_LABEL, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("STATIC"), w!("واژه"), 45, 588, 120, 24, SETTINGS_WORD_SIZE_LABEL, SS_CENTER_LOCAL);
            add_control(hwnd, w!("STATIC"), w!("اصلی"), 185, 588, 120, 24, SETTINGS_PRIMARY_SIZE_LABEL, SS_CENTER_LOCAL);
            add_control(hwnd, w!("STATIC"), w!("بیشتر"), 325, 588, 120, 24, SETTINGS_SECONDARY_SIZE_LABEL, SS_CENTER_LOCAL);
            add_control(hwnd, w!("STATIC"), w!("جزئیات"), 465, 588, 120, 24, SETTINGS_DETAILS_SIZE_LABEL, SS_CENTER_LOCAL);
            add_control(hwnd, w!("EDIT"), w!(""), 70, 614, 70, 34, SETTINGS_WORD_SIZE, ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 210, 614, 70, 34, SETTINGS_PRIMARY_SIZE, ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 350, 614, 70, 34, SETTINGS_SECONDARY_SIZE, ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 490, 614, 70, 34, SETTINGS_DETAILS_SIZE, ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!("نشان شناور کنار متن انتخاب‌شده ظاهر می‌شود و با لبهٔ صفحه هم‌تراز می‌ماند."), 45, 650, 560, 28, 3107, SS_RIGHT_LOCAL);

            add_control(hwnd, w!("STATIC"), w!("LingoLumia v1.0.4"), 45, 132, 560, 42, SETTINGS_ABOUT_VERSION_LABEL, SS_CENTER_LOCAL);
            add_control(hwnd, w!("STATIC"), w!("واژه‌نامهٔ انگلیسی به فارسی به‌صورت آفلاین در برنامه است."), 45, 194, 560, 52, SETTINGS_ABOUT_DICTIONARY_LABEL, SS_CENTER_LOCAL);
            add_control(hwnd, w!("STATIC"), w!("سازنده: Armin Narimani"), 45, 558, 560, 36, SETTINGS_ABOUT_CREATOR_LABEL, SS_CENTER_LOCAL);
            add_control(hwnd, w!("BUTTON"), w!("arminnarimani.ir  ↗"), 190, 604, 270, 42, SETTINGS_SITE_LINK, BS_PUSHBUTTON | WS_TABSTOP);

            add_control(hwnd, w!("BUTTON"), w!("ذخیرهٔ تنظیمات"), 420, 680, 185, 40, SETTINGS_SAVE, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("به‌روزرسانی واژه‌نامه"), 220, 680, 185, 40, CHECK_UPDATES_BUTTON, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!(""), 30, 730, 575, 30, SETTINGS_STATUS, SS_RIGHT_LOCAL);
            let config = current_settings();
            set_control_text(hwnd, SETTINGS_SIZE, &config.size.to_string());
            set_control_text(hwnd, SETTINGS_OPACITY, &config.opacity.to_string());
            set_control_text(hwnd, SETTINGS_COLOR, &format!("#{:06X}", config.color));
            set_control_text(hwnd, SETTINGS_TEXT_COLOR, &format!("#{:06X}", config.text_color));
            set_control_text(hwnd, SETTINGS_BACKGROUND, &format!("#{:06X}", config.background));
            set_control_text(hwnd, SETTINGS_FONT, &config.font);
            set_control_text(hwnd, SETTINGS_FONT_SIZE, &config.font_size.to_string());
            for (id, value) in [(SETTINGS_WORD_SIZE, config.word_font_size), (SETTINGS_PRIMARY_SIZE, config.primary_font_size), (SETTINGS_SECONDARY_SIZE, config.secondary_font_size), (SETTINGS_DETAILS_SIZE, config.details_font_size)] {
                set_control_text(hwnd, id, &value.to_string());
            }
            set_control_text(hwnd, SETTINGS_HOTKEY, &config.hotkey);
            set_combo_items(hwnd, SETTINGS_THEME, &["System", "Light", "Dark"], &config.theme);
            set_combo_items(hwnd, SETTINGS_STYLE, &["Liquid Glass", "Soft", "Classic"], &config.style);
            set_combo_items(hwnd, SETTINGS_SHAPE, &["Round", "Circle"], &config.shape);
            for id in [SETTINGS_THEME, SETTINGS_STYLE, SETTINGS_SHAPE] {
                if let Ok(combo) = GetDlgItem(Some(hwnd), id as i32) {
                    let _ = SetWindowTheme(combo, w!("Explorer"), PCWSTR::null());
                    let _ = SendMessageW(combo, 0x1701, Some(WPARAM(6)), Some(LPARAM(0)));
                    let _ = SendMessageW(combo, 0x0160, Some(WPARAM(245)), Some(LPARAM(0)));
                }
            }
            for (id, value) in [(SETTINGS_STARTUP, config.startup), (SETTINGS_EN_FA, config.en_fa), (SETTINGS_FA_EN, config.fa_en), (SETTINGS_SHOW_PRONUNCIATION, config.show_pronunciation), (SETTINGS_SHOW_EXAMPLE, config.show_example)] {
                if let Ok(control) = GetDlgItem(Some(hwnd), id as i32) { let _ = SendMessageW(control, 0x00F1, Some(WPARAM(if value { 1 } else { 0 })), Some(LPARAM(0))); }
            }
            select_settings_tab(hwnd, SETTINGS_TAB_GENERAL);
            LRESULT(0)
        }
        WM_COMMAND if (wparam.0 & 0xffff) == SETTINGS_TAB_GENERAL => { select_settings_tab(hwnd, SETTINGS_TAB_GENERAL); LRESULT(0) }
        WM_COMMAND if (wparam.0 & 0xffff) == SETTINGS_TAB_APPEARANCE => { select_settings_tab(hwnd, SETTINGS_TAB_APPEARANCE); LRESULT(0) }
        WM_COMMAND if (wparam.0 & 0xffff) == SETTINGS_TAB_ABOUT => { select_settings_tab(hwnd, SETTINGS_TAB_ABOUT); LRESULT(0) }
        WM_COMMAND if (wparam.0 & 0xffff) == SETTINGS_SITE_LINK => {
            let _ = ShellExecuteW(Some(hwnd), w!("open"), w!("https://arminnarimani.ir"), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
            LRESULT(0)
        }
        WM_COMMAND if (wparam.0 & 0xffff) == SETTINGS_SAVE => { save_settings_from_ui(hwnd); LRESULT(0) }
        WM_COMMAND if (wparam.0 & 0xffff) == CHECK_UPDATES_BUTTON => { start_manual_dictionary_update(hwnd); LRESULT(0) }
        WM_DRAWITEM => { draw_button(lparam); LRESULT(1) }
        WM_DICTIONARY_UPDATE_DONE => {
            let status = match wparam.0 {
                1 => "واژه‌نامه به نسخهٔ تازه به‌روزرسانی شد.",
                0 => "واژه‌نامه از قبل به‌روز است.",
                _ => "به‌روزرسانی ناموفق بود؛ اتصال اینترنت و مخزن را بررسی کن.",
            };
            set_control_text(hwnd, SETTINGS_STATUS, status);
            if let Ok(button) = GetDlgItem(Some(hwnd), CHECK_UPDATES_BUTTON as i32) { let _ = EnableWindow(button, true); }
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN => control_color(message, wparam),
        WM_ERASEBKGND => paint_window_background(wparam),
        WM_CLOSE => { let _ = DestroyWindow(hwnd); LRESULT(0) }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn select_settings_tab(hwnd: HWND, tab: usize) {
    SETTINGS_TAB_CURRENT.store(tab as isize, Ordering::Relaxed);
    let mut child = GetWindow(hwnd, GW_CHILD).unwrap_or_default();
    while !child.0.is_null() {
        let id = GetDlgCtrlID(child) as usize;
        let visible = match id {
            SETTINGS_TAB_GENERAL | SETTINGS_TAB_APPEARANCE | SETTINGS_TAB_ABOUT => true,
            SETTINGS_HOTKEY | SETTINGS_STARTUP | SETTINGS_EN_FA | SETTINGS_FA_EN
            | SETTINGS_GENERAL_HOTKEY_LABEL | SETTINGS_GENERAL_CAPTURE_LABEL => tab == SETTINGS_TAB_GENERAL,
            SETTINGS_SIZE | SETTINGS_OPACITY | SETTINGS_COLOR | SETTINGS_TEXT_COLOR | SETTINGS_BACKGROUND
            | SETTINGS_FONT | SETTINGS_FONT_SIZE | SETTINGS_THEME | SETTINGS_STYLE | SETTINGS_SHAPE
            | SETTINGS_WORD_SIZE | SETTINGS_PRIMARY_SIZE | SETTINGS_SECONDARY_SIZE | SETTINGS_DETAILS_SIZE
            | SETTINGS_SHOW_PRONUNCIATION | SETTINGS_SHOW_EXAMPLE
            | SETTINGS_APPEARANCE_SIZE_LABEL | SETTINGS_APPEARANCE_COLOR_LABEL | SETTINGS_APPEARANCE_FONT_LABEL
            | SETTINGS_APPEARANCE_THEME_LABEL | SETTINGS_APPEARANCE_STYLE_LABEL | SETTINGS_APPEARANCE_SHAPE_LABEL
            | SETTINGS_APPEARANCE_DETAILS_LABEL | SETTINGS_APPEARANCE_FONTS_LABEL
            | SETTINGS_WORD_SIZE_LABEL | SETTINGS_PRIMARY_SIZE_LABEL | SETTINGS_SECONDARY_SIZE_LABEL
            | SETTINGS_DETAILS_SIZE_LABEL | 3107 => tab == SETTINGS_TAB_APPEARANCE,
            SETTINGS_ABOUT_VERSION_LABEL | SETTINGS_ABOUT_CREATOR_LABEL | SETTINGS_ABOUT_DICTIONARY_LABEL
            | SETTINGS_SITE_LINK => tab == SETTINGS_TAB_ABOUT,
            _ => true,
        };
        let _ = ShowWindow(child, if visible { SW_SHOW } else { SW_HIDE });
        child = GetWindow(child, GW_HWNDNEXT).unwrap_or_default();
    }
    let _ = InvalidateRect(Some(hwnd), None, true);
}

unsafe fn add_control(parent: HWND, class: PCWSTR, title: PCWSTR, x: i32, y: i32, width: i32, height: i32, id: usize, extra_style: WINDOW_STYLE) -> HWND {
    let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
    let control = CreateWindowExW(WINDOW_EX_STYLE(0), class, title, WS_CHILD | WS_VISIBLE | WS_TABSTOP | extra_style,
        x, y, width, height, Some(parent),
        if id == 0 { None } else { Some(HMENU(id as *mut _)) }, Some(instance), None)
        .unwrap_or_default();
    if !control.0.is_null() { apply_ui_font(control); }
    control
}

unsafe fn open_search(x: i32, y: i32, owner: HWND, initial: Option<&str>, status: Option<&str>) {
    let active = HWND(ACTIVE_SEARCH.load(Ordering::Relaxed) as *mut _);
    if !active.0.is_null() && IsWindow(Some(active)).as_bool() {
        if let Some(text) = initial {
            if let Ok(input) = GetDlgItem(Some(active), SEARCH_INPUT as i32) { set_text(input, text); }
            run_search(active);
        } else if let Some(message) = status {
            if let Ok(input) = GetDlgItem(Some(active), SEARCH_INPUT as i32) { set_text(input, ""); }
            if let Ok(result) = GetDlgItem(Some(active), SEARCH_RESULT as i32) { set_text(result, message); }
        }
        let _ = ShowWindow(active, SW_SHOW);
        let _ = SetForegroundWindow(active);
        return;
    }
    let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
    if let Ok(hwnd) = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, SEARCH_CLASS, w!("LingoLumia"),
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU, x, y, 500, 450, Some(owner), None, Some(instance), None) {
        ACTIVE_SEARCH.store(hwnd.0 as isize, Ordering::Relaxed);
        apply_glass(hwnd);
        if let Some(text) = initial {
            if let Ok(input) = GetDlgItem(Some(hwnd), SEARCH_INPUT as i32) { set_text(input, text); }
        }
        if let Some(message) = status {
            if let Ok(result) = GetDlgItem(Some(hwnd), SEARCH_RESULT as i32) { set_text(result, message); }
        }
        let _ = ShowWindow(hwnd, SW_SHOW);
        if initial.is_some() { run_search(hwnd); }
    }
}

unsafe fn open_search_for_text(owner: HWND, initial: Option<&str>, status: Option<&str>) {
    let mut rect = RECT::default();
    let _ = GetWindowRect(owner, &mut rect);
    let (x, y) = popup_position(&rect, 500, 450);
    open_search(x, y, owner, initial, status);
}

unsafe fn open_main_window(_owner: HWND) {
    let active = HWND(ACTIVE_SEARCH.load(Ordering::Relaxed) as *mut _);
    if !active.0.is_null() && IsWindow(Some(active)).as_bool() {
        let _ = ShowWindow(active, SW_RESTORE);
        let _ = SetForegroundWindow(active);
        return;
    }
    let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
    let screen_height = GetSystemMetrics(SM_CYSCREEN);
    if let Ok(hwnd) = CreateWindowExW(WINDOW_EX_STYLE(0), SEARCH_CLASS, w!("LingoLumia"),
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, 24, (screen_height - 560).max(24), 660, 520,
        None, None, Some(instance), None) {
        ACTIVE_SEARCH.store(hwnd.0 as isize, Ordering::Relaxed);
        apply_glass(hwnd);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

unsafe fn open_main_window_with_message(owner: HWND, message: &str) {
    open_main_window(owner);
    let active = HWND(ACTIVE_SEARCH.load(Ordering::Relaxed) as *mut _);
    if !active.0.is_null() { set_control_text(active, SEARCH_RESULT, message); }
}

unsafe fn open_translation_popup_for_selection(owner: HWND) {
    match read_selection_for_action(owner) {
        Ok(text) => { cache_selection(&text); open_translation_popup(owner, &text); }
        Err(error) => if let Some(text) = cached_selection() {
            open_translation_popup(owner, &text);
        } else {
            open_main_window_with_message(owner, error.message());
        },
    }
}

unsafe fn open_translation_popup(owner: HWND, text: &str) {
    let existing = HWND(ACTIVE_POPUP.load(Ordering::Relaxed) as *mut _);
    if !existing.0.is_null() && IsWindow(Some(existing)).as_bool() { let _ = DestroyWindow(existing); }
    let mut anchor = RECT::default();
    let _ = GetWindowRect(owner, &mut anchor);
    if let Some(bounds) = selected_text_bounds() { anchor = bounds; }
    let (x, y) = popup_position(&anchor, 460, 540);
    let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
    if let Ok(hwnd) = CreateWindowExW(WINDOW_EX_STYLE(0), POPUP_CLASS, w!("LingoLumia"),
        WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME, x, y, 480, 590, Some(owner), None, Some(instance), None) {
        ACTIVE_POPUP.store(hwnd.0 as isize, Ordering::Relaxed);
        let query = text.split_whitespace().next().unwrap_or(text).trim_matches(|c: char| !c.is_alphanumeric());
        let path = DATA_DIR.get().map(|dir| database::database_path(dir));
        let entries = path.and_then(|path| database::search(&path, query).ok()).unwrap_or_default();
        let selected = text.trim();
        let parts = entries.first().map(|entry| meaning_parts(&entry.meaning)).unwrap_or_default();
        let primary = if parts.is_empty() { "ترجمه‌ای در واژه‌نامه پیدا نشد.".to_owned() }
            else { parts.iter().take(3).cloned().collect::<Vec<_>>().join("  •  ") };
        let complete_meaning = entries.first().map(|entry| entry.meaning.clone()).unwrap_or_else(|| primary.clone());
        let more = if parts.len() > 3 { format!("معانی بیشتر: {}", parts.iter().skip(3).cloned().collect::<Vec<_>>().join("، ")) } else { String::new() };
        let pronunciation = entries.first().and_then(|entry| entry.pronunciation.as_deref()).map(|value| format!("تلفظ  /{value}/")).unwrap_or_default();
        let synonyms = entries.first().and_then(|entry| entry.synonyms.as_deref()).map(|value| format!("مترادف‌ها  {value}")).unwrap_or_default();
        let example = entries.first().map(|entry| format!("نمونهٔ ترجمه  «{}»  ←  «{}»", entry.headword, parts.first().cloned().unwrap_or_else(|| entry.meaning.clone()))).unwrap_or_default();
        set_control_text(hwnd, 110, selected);
        set_control_text(hwnd, 111, &complete_meaning);
        set_control_text(hwnd, 112, &more);
        set_control_text(hwnd, 113, &primary);
        set_control_text(hwnd, 114, &pronunciation);
        set_control_text(hwnd, 115, &synonyms);
        set_control_text(hwnd, 116, &example);
        let config = current_settings();
        layout_translation_popup(hwnd, &config, !more.is_empty(), !pronunciation.is_empty(), !synonyms.is_empty());
        apply_popup_font_sizes(hwnd, &config);
        apply_glass(hwnd);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

unsafe extern "system" fn translation_popup_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_CREATE => {
            add_control(hwnd, w!("STATIC"), w!(""), 20, 17, 414, 38, 110, SS_RIGHT_LOCAL);
            let translation = add_control(hwnd, w!("STATIC"), w!(""), 0, 0, 1, 1, 111, SS_RIGHT_LOCAL);
            let _ = ShowWindow(translation, SW_HIDE);
            add_control(hwnd, w!("EDIT"), w!(""), 20, 148, 414, 72, 112,
                ES_MULTILINE_LOCAL | ES_AUTOVSCROLL_LOCAL | ES_READONLY_LOCAL | ES_RIGHT_LOCAL | WS_BORDER | WS_VSCROLL | WS_TABSTOP);
            add_control(hwnd, w!("EDIT"), w!(""), 20, 66, 414, 72, 113,
                ES_MULTILINE_LOCAL | ES_AUTOVSCROLL_LOCAL | ES_READONLY_LOCAL | ES_RIGHT_LOCAL | WS_BORDER | WS_VSCROLL | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!(""), 20, 200, 414, 30, 114, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("STATIC"), w!(""), 20, 240, 414, 36, 115, SS_RIGHT_LOCAL);
            add_control(hwnd, w!("EDIT"), w!(""), 20, 286, 414, 140, 116,
                ES_MULTILINE_LOCAL | ES_AUTOVSCROLL_LOCAL | ES_READONLY_LOCAL | ES_RIGHT_LOCAL | WS_BORDER | WS_VSCROLL);
            add_control(hwnd, w!("BUTTON"), w!("⧉"), 20, 448, 48, 38, SEARCH_COPY, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("⚙"), 386, 448, 48, 38, SETTINGS_BUTTON, BS_PUSHBUTTON | WS_TABSTOP);
            add_popup_tooltip(hwnd, SEARCH_COPY, w!("کپی ترجمه"));
            add_popup_tooltip(hwnd, SETTINGS_BUTTON, w!("تنظیمات"));
            LRESULT(0)
        }
        WM_COMMAND => match wparam.0 & 0xffff {
            SEARCH_COPY => {
                let text = get_control_text(hwnd, 111);
                let _ = capture::write_clipboard_text(hwnd, &text);
                LRESULT(0)
            }
            SETTINGS_BUTTON => { open_settings(hwnd); LRESULT(0) }
            _ => LRESULT(0),
        },
        WM_ACTIVATE if (wparam.0 & 0xffff) == 0 => { let _ = DestroyWindow(hwnd); LRESULT(0) }
        WM_SIZE => {
            let width = (lparam.0 as u32 & 0xffff) as i32;
            let height = ((lparam.0 as u32 >> 16) & 0xffff) as i32;
            if width > 0 && height > 0 {
                if let Ok(button) = GetDlgItem(Some(hwnd), SEARCH_COPY as i32) { let _ = MoveWindow(button, 20, height - 66, 48, 38, true); }
                if let Ok(button) = GetDlgItem(Some(hwnd), SETTINGS_BUTTON as i32) { let _ = MoveWindow(button, width - 68, height - 66, 48, 38, true); }
                let config = current_settings();
                layout_translation_popup(hwnd, &config, !get_control_text(hwnd, 112).trim().is_empty(), !get_control_text(hwnd, 114).trim().is_empty(), !get_control_text(hwnd, 115).trim().is_empty());
            }
            LRESULT(0)
        }
        WM_DRAWITEM => { draw_button(lparam); LRESULT(1) }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN => control_color(message, wparam),
        WM_ERASEBKGND => paint_window_background(wparam),
        WM_NCDESTROY => {
            if ACTIVE_POPUP.load(Ordering::Relaxed) == hwnd.0 as isize { ACTIVE_POPUP.store(0, Ordering::Relaxed); }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

fn meaning_parts(meaning: &str) -> Vec<String> {
    meaning.split(|character| matches!(character, '،' | '؛' | ';' | '|'))
        .map(str::trim).filter(|part| !part.is_empty()).map(str::to_owned).collect()
}

unsafe fn layout_translation_popup(hwnd: HWND, config: &settings::Settings, has_more: bool, has_pronunciation: bool, has_synonyms: bool) {
    let mut client = RECT::default();
    let _ = GetClientRect(hwnd, &mut client);
    let width = (client.right - 40).max(120);
    let content_bottom = (client.bottom - 82).max(180);
    if let Ok(word) = GetDlgItem(Some(hwnd), 110) { let _ = MoveWindow(word, 20, 18, width, 40, true); }
    if let Ok(primary) = GetDlgItem(Some(hwnd), 113) { let _ = MoveWindow(primary, 20, 66, width, 72, true); }
    let mut y = 148;
    if let Ok(more) = GetDlgItem(Some(hwnd), 112) {
        let _ = ShowWindow(more, if has_more { SW_SHOW } else { SW_HIDE });
        if has_more { let _ = MoveWindow(more, 20, y, width, 72, true); y += 82; }
    }
    if let Ok(pronunciation) = GetDlgItem(Some(hwnd), 114) {
        let show = config.show_pronunciation && has_pronunciation;
        let _ = ShowWindow(pronunciation, if show { SW_SHOW } else { SW_HIDE });
        if show { let _ = MoveWindow(pronunciation, 20, y, width, 34, true); y += 42; }
    }
    if let Ok(synonyms) = GetDlgItem(Some(hwnd), 115) {
        let _ = ShowWindow(synonyms, if has_synonyms { SW_SHOW } else { SW_HIDE });
        if has_synonyms { let _ = MoveWindow(synonyms, 20, y, width, 40, true); y += 48; }
    }
    if let Ok(example) = GetDlgItem(Some(hwnd), 116) {
        let show = config.show_example && !get_text(example).trim().is_empty();
        let _ = ShowWindow(example, if show { SW_SHOW } else { SW_HIDE });
        if show {
            let _ = MoveWindow(example, 20, y, width, (content_bottom - y).max(72), true);
        }
    }
}

unsafe fn apply_popup_font_sizes(hwnd: HWND, config: &settings::Settings) {
    for (id, size, bold) in [(110, config.word_font_size, false), (112, config.secondary_font_size, false),
        (113, config.primary_font_size, true), (114, config.details_font_size, false),
        (115, config.details_font_size, false), (116, config.details_font_size, false)] {
        if let Ok(control) = GetDlgItem(Some(hwnd), id) {
            let font = create_ui_font_weight(&config.font, size, if bold { FW_BOLD.0 as i32 } else { FW_NORMAL.0 as i32 });
            let _ = SendMessageW(control, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
        }
    }
    layout_translation_popup(hwnd, config, !get_control_text(hwnd, 112).trim().is_empty(),
        !get_control_text(hwnd, 114).trim().is_empty(), !get_control_text(hwnd, 115).trim().is_empty());
}

unsafe fn open_search_for_selection(owner: HWND) {
    match read_selection_for_action(owner) {
        Ok(text) => {
            cache_selection(&text);
            open_search_for_text(owner, Some(&text), None);
        }
        Err(error) => {
            if let Some(text) = cached_selection() {
                open_search_for_text(owner, Some(&text), None);
            } else {
                open_search_for_text(owner, None, Some(error.message()));
            }
        }
    }
}

unsafe fn open_settings(owner: HWND) {
    let float = HWND(ACTIVE_FLOAT.load(Ordering::Relaxed) as *mut _);
    let settings_owner = if !float.0.is_null() && IsWindow(Some(float)).as_bool() { float } else { owner };
    let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
    let mut badge_rect = RECT::default();
    let _ = GetWindowRect(owner, &mut badge_rect);
    let (x, y) = popup_position(&badge_rect, 650, 790);
    if let Ok(hwnd) = CreateWindowExW(WINDOW_EX_STYLE(0), SETTINGS_CLASS, w!("LingoLumia  |  تنظیمات"),
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU, x, y, 650, 790, Some(settings_owner), None, Some(instance), None) {
        apply_glass(hwnd);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

unsafe fn add_popup_tooltip(parent: HWND, control_id: usize, text: PCWSTR) {
    let Ok(control) = GetDlgItem(Some(parent), control_id as i32) else { return; };
    let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
    let Ok(tooltip) = CreateWindowExW(WS_EX_TOPMOST, TOOLTIPS_CLASSW, PCWSTR::null(),
        WS_POPUP | WINDOW_STYLE(TTS_ALWAYSTIP), CW_USEDEFAULT, CW_USEDEFAULT, CW_USEDEFAULT, CW_USEDEFAULT,
        Some(parent), None, Some(instance), None) else { return; };
    let info = TTTOOLINFOW {
        cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
        uFlags: TTF_IDISHWND | TTF_SUBCLASS,
        hwnd: parent,
        uId: control.0 as usize,
        lpszText: PWSTR(text.0 as *mut u16),
        ..Default::default()
    };
    let _ = SendMessageW(tooltip, TTM_ADDTOOLW, Some(WPARAM(0)), Some(LPARAM(&info as *const _ as isize)));
}

unsafe fn start_manual_dictionary_update(hwnd: HWND) {
    set_control_text(hwnd, SETTINGS_STATUS, "در حال بررسی Release رسمی واژه‌نامه...");
    let Some(data_dir) = DATA_DIR.get().cloned() else {
        set_control_text(hwnd, SETTINGS_STATUS, "مسیر دادهٔ برنامه پیدا نشد.");
        return;
    };
    if let Ok(button) = GetDlgItem(Some(hwnd), CHECK_UPDATES_BUTTON as i32) { let _ = EnableWindow(button, false); }
    let window_handle = hwnd.0 as isize;
    std::thread::spawn(move || {
        dictionary_update::mark_check_attempt(&data_dir);
        let code = match dictionary_update::check_latest_and_update(&data_dir) {
            Ok(dictionary_update::UpdateOutcome::Updated(_version)) => 1,
            Ok(dictionary_update::UpdateOutcome::Current(_version)) => 0,
            Err(_) => 2,
        };
        let hwnd = HWND(window_handle as _);
        let _ = PostMessageW(Some(hwnd), WM_DICTIONARY_UPDATE_DONE, WPARAM(code), LPARAM(0));
    });
}

unsafe fn read_active_selection_with_bounds(own_window: HWND) -> Result<(String, Option<RECT>), capture::CaptureError> {
    let foreground = GetForegroundWindow();
    if foreground.0.is_null() || foreground == own_window {
        return Err(capture::CaptureError::FocusChanged);
    }
    let mut gui = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    let thread_id = GetWindowThreadProcessId(foreground, None);
    if thread_id == 0 || GetGUIThreadInfo(thread_id, &mut gui).is_err() {
        return Err(capture::CaptureError::FocusChanged);
    }
    UI_AUTOMATION.with(|slot| {
        let slot = slot.borrow();
        match slot.as_ref() {
            Some(automation) => capture::selected_text_with_bounds(automation, foreground, gui.hwndFocus, own_window),
            None => Err(capture::CaptureError::ReadFailed),
        }
    })
}

unsafe fn read_active_selection(own_window: HWND) -> Result<String, capture::CaptureError> {
    read_active_selection_with_bounds(own_window).map(|(text, _)| text)
}

unsafe fn read_selection_for_action(own_window: HWND) -> Result<String, capture::CaptureError> {
    match read_active_selection(own_window) {
        Ok(text) => Ok(text),
        Err(_) => capture::copy_selected_text(own_window),
    }
}

fn cache_selection(text: &str) {
    ACTIVE_SELECTION.with(|slot| *slot.borrow_mut() = Some((text.to_owned(), Instant::now())));
}

fn cached_selection() -> Option<String> {
    ACTIVE_SELECTION.with(|slot| {
        slot.borrow().as_ref().and_then(|(text, at)| {
            (at.elapsed().as_millis() <= SELECTION_GRACE_MS).then(|| text.clone())
        })
    })
}

unsafe fn refresh_selection_state(hwnd: HWND) {
    let (selected, bounds) = match read_active_selection_with_bounds(hwnd) {
        Ok((text, bounds)) => {
            cache_selection(&text);
            if let Some(mut store) = SELECTION_BOUNDS.get_or_init(|| Mutex::new(None)).lock().ok() { *store = bounds; }
            (true, bounds)
        }
        Err(_) => (false, None),
    };
    if !selected { if let Some(mut store) = SELECTION_BOUNDS.get().and_then(|bounds| bounds.lock().ok()) { *store = None; } }
    set_badge_opacity(hwnd, selected);
    let icon = HWND(ACTIVE_SELECTION_ICON.load(Ordering::Relaxed) as *mut _);
    if let Some(bounds) = bounds {
        let width = 34;
        let height = 34;
        let (x, y) = selection_icon_position(&bounds, width, height);
        if !icon.0.is_null() && IsWindow(Some(icon)).as_bool() {
            let _ = SetWindowPos(icon, Some(HWND_TOPMOST), x, y, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        } else {
            let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            if let Ok(created) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                SELECTION_ICON_CLASS, w!("LingoLumia Translate"), WS_POPUP, x, y, width, height,
                None, None, Some(instance), None) {
                ACTIVE_SELECTION_ICON.store(created.0 as isize, Ordering::Relaxed);
                let alpha = ((current_settings().opacity as u16 * 230) / 100) as u8;
                let _ = SetLayeredWindowAttributes(created, COLORREF(0), alpha, LWA_ALPHA);
                let _ = ShowWindow(created, SW_SHOWNOACTIVATE);
            }
        }
    } else if !icon.0.is_null() && IsWindow(Some(icon)).as_bool() { let _ = ShowWindow(icon, SW_HIDE); }
}

fn selected_text_bounds() -> Option<RECT> {
    SELECTION_BOUNDS.get().and_then(|store| store.lock().ok().and_then(|rect| *rect))
}

fn selection_icon_position(selection: &RECT, width: i32, height: i32) -> (i32, i32) {
    unsafe {
        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_height = GetSystemMetrics(SM_CYSCREEN);
        let mut x = selection.right + 7;
        if x + width > screen_width - 6 { x = selection.left - width - 7; }
        x = x.clamp(6, (screen_width - width - 6).max(6));
        let y = (selection.top - height - 8).clamp(6, (screen_height - height - 48).max(6));
        (x, y)
    }
}

unsafe fn persist_badge_position(hwnd: HWND) {
    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect).is_err() { return; }
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    let screen_width = GetSystemMetrics(SM_CXSCREEN);
    let screen_height = GetSystemMetrics(SM_CYSCREEN);
    let snap = 22;
    let x = if rect.left < snap { 0 } else if rect.right > screen_width - snap { screen_width - width } else { rect.left };
    let y = if rect.top < snap { 0 } else if rect.bottom > screen_height - snap { screen_height - height - 48 } else { rect.top };
    let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
    if let Some(store) = SETTINGS.get() {
        if let Ok(mut config) = store.lock() {
            config.x = x;
            config.y = y;
            if let Some(dir) = DATA_DIR.get() { let _ = config.save(dir); }
        }
    }
}

fn popup_position(badge: &RECT, width: i32, height: i32) -> (i32, i32) {
    let (screen_width, screen_height) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let right = badge.right + 12;
    let x = if right + width <= screen_width - 8 { right } else { (badge.left - width - 12).max(8) };
    let y = badge.top.clamp(8, (screen_height - height - 48).max(8));
    (x, y)
}

fn current_settings() -> settings::Settings {
    SETTINGS.get().and_then(|store| store.lock().ok().map(|config| config.clone()))
        .unwrap_or_default()
}

fn normalize_hotkey(value: &str) -> Option<String> {
    let (mods, key) = parse_hotkey(value)?;
    let mut parts = Vec::new();
    if mods.0 & 0x0002 != 0 { parts.push("Ctrl".to_owned()); }
    if mods.0 & 0x0001 != 0 { parts.push("Alt".to_owned()); }
    if mods.0 & 0x0004 != 0 { parts.push("Shift".to_owned()); }
    if mods.0 & 0x0008 != 0 { parts.push("Win".to_owned()); }
    let key_name = match key {
        0x20 => "Space".to_owned(),
        0x70..=0x7b => format!("F{}", key - 0x6f),
        _ => char::from_u32(key)?.to_string(),
    };
    parts.push(key_name);
    Some(parts.join("+"))
}

fn parse_hotkey(value: &str) -> Option<(windows::Win32::UI::Input::KeyboardAndMouse::HOT_KEY_MODIFIERS, u32)> {
    use windows::Win32::UI::Input::KeyboardAndMouse::HOT_KEY_MODIFIERS;
    let tokens = value.split('+').map(str::trim).filter(|part| !part.is_empty()).collect::<Vec<_>>();
    if tokens.len() < 2 { return None; }
    let mut flags = 0u32;
    let mut key = None;
    for token in tokens {
        match token.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => flags |= 0x0002,
            "alt" => flags |= 0x0001,
            "shift" => flags |= 0x0004,
            "win" | "windows" => flags |= 0x0008,
            other => {
                if key.is_some() { return None; }
                let upper = other.to_ascii_uppercase();
                let code = if upper == "SPACE" { 0x20 }
                    else if upper == "INSERT" { 0x2d }
                    else if upper == "DELETE" { 0x2e }
                    else if upper == "TAB" { 0x09 }
                    else if upper == "ESC" || upper == "ESCAPE" { 0x1b }
                    else if let Some(number) = upper.strip_prefix('F').and_then(|s| s.parse::<u32>().ok()).filter(|n| (1..=12).contains(n)) { 0x6f + number }
                    else if upper.len() == 1 && upper.as_bytes()[0].is_ascii_alphanumeric() { upper.as_bytes()[0] as u32 }
                    else { return None; };
                key = Some(code);
            }
        }
    }
    let key = key?;
    if flags == 0 { return None; }
    Some((HOT_KEY_MODIFIERS(flags), key))
}

fn checkbox_value(hwnd: HWND, id: usize) -> bool {
    unsafe { GetDlgItem(Some(hwnd), id as i32).map(|control| SendMessageW(control, 0x00F0, None, None).0 == 1).unwrap_or(false) }
}

fn sync_startup(enabled: bool) {
    let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) else { return; };
    let path = appdata.join(r"Microsoft\Windows\Start Menu\Programs\Startup\LingoLumia.cmd");
    if !enabled { let _ = std::fs::remove_file(path); return; }
    let Ok(executable) = std::env::current_exe() else { return; };
    if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
    let command = format!("@start \"\" \"{}\"\r\n", executable.display());
    let _ = std::fs::write(path, command);
}

fn resolved_colors(config: &settings::Settings) -> (u32, u32) {
    let light = match config.theme.as_str() {
        "Light" => true,
        "Dark" => false,
        _ => windows_uses_light_theme(),
    };
    let default = settings::Settings::default();
    let text = if config.text_color == default.text_color { if light { 0x20202A } else { 0xF5EFFF } } else { config.text_color };
    let background = if config.background == default.background { if light { 0xF4F1F8 } else { 0x25222C } } else { config.background };
    (text, background)
}

fn windows_uses_light_theme() -> bool {
    unsafe {
        let mut value = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status = RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, None, Some((&mut value as *mut u32).cast()), Some(&mut size));
        status.0 == 0 && value != 0
    }
}

unsafe fn save_settings_from_ui(hwnd: HWND) {
    let size_text = get_control_text(hwnd, SETTINGS_SIZE);
    let opacity_text = get_control_text(hwnd, SETTINGS_OPACITY);
    let color_text = get_control_text(hwnd, SETTINGS_COLOR);
    let text_color_text = get_control_text(hwnd, SETTINGS_TEXT_COLOR);
    let background_text = get_control_text(hwnd, SETTINGS_BACKGROUND);
    let font_text = get_control_text(hwnd, SETTINGS_FONT);
    let font_size_text = get_control_text(hwnd, SETTINGS_FONT_SIZE);
    let word_size_text = get_control_text(hwnd, SETTINGS_WORD_SIZE);
    let primary_size_text = get_control_text(hwnd, SETTINGS_PRIMARY_SIZE);
    let secondary_size_text = get_control_text(hwnd, SETTINGS_SECONDARY_SIZE);
    let details_size_text = get_control_text(hwnd, SETTINGS_DETAILS_SIZE);
    let hotkey_text = get_control_text(hwnd, SETTINGS_HOTKEY);
    let theme_text = get_control_text(hwnd, SETTINGS_THEME);
    let style_text = get_control_text(hwnd, SETTINGS_STYLE);
    let shape_text = get_control_text(hwnd, SETTINGS_SHAPE);
    let parsed = (|| {
        let size = size_text.trim().parse::<i32>().ok()?.clamp(28, 64);
        let opacity = opacity_text.trim().parse::<u8>().ok()?.clamp(35, 100);
        let color = settings::parse_color(color_text.trim())?;
        let text_color = settings::parse_color(text_color_text.trim())?;
        let background = settings::parse_color(background_text.trim())?;
        let font = if font_text.trim().eq_ignore_ascii_case("iransans") { "IRANSans" } else { "Vazir" };
        let font_size = font_size_text.trim().parse::<i32>().ok()?.clamp(12, 30);
        let word_size = word_size_text.trim().parse::<i32>().ok()?.clamp(12, 36);
        let primary_size = primary_size_text.trim().parse::<i32>().ok()?.clamp(14, 42);
        let secondary_size = secondary_size_text.trim().parse::<i32>().ok()?.clamp(12, 36);
        let details_size = details_size_text.trim().parse::<i32>().ok()?.clamp(11, 30);
        let hotkey = normalize_hotkey(&hotkey_text)?;
        let (mods, key) = parse_hotkey(&hotkey)?;
        let theme = match theme_text.trim().to_ascii_lowercase().as_str() {
            "system" => "System", "light" => "Light", "dark" => "Dark", _ => return None,
        };
        let style = match style_text.trim().to_ascii_lowercase().as_str() {
            "liquid glass" | "glass" => "Liquid Glass", "soft" => "Soft", "classic" => "Classic", _ => return None,
        };
        let shape = match shape_text.trim().to_ascii_lowercase().as_str() {
            "round" | "rounded" => "Round", "circle" => "Circle", _ => return None,
        };
        Some((size, opacity, color, text_color, background, font.to_owned(), font_size,
            word_size, primary_size, secondary_size, details_size,
            hotkey, mods, key, theme.to_owned(), style.to_owned(), shape.to_owned()))
    })();
    let Some((size, opacity, color, text_color, background, font, font_size, word_size, primary_size, secondary_size, details_size, hotkey, mods, key, theme, style, shape)) = parsed else {
        let message = wide("مقادیر را بررسی کن: رنگ‌ها #RRGGBB، تم System/Light/Dark، مدل Liquid Glass/Soft/Classic و شکل Round/Circle است. میانبر باید حداقل یک کلید و یک اصلاح‌گر داشته باشد.");
        let _ = MessageBoxW(Some(hwnd), PCWSTR(message.as_ptr()), w!("LingoLumia"), MB_ICONWARNING | MB_OK);
        return;
    };
    let main_window = HWND(ACTIVE_FLOAT.load(Ordering::Relaxed) as *mut _);
    if !main_window.0.is_null() {
        let old_mods = HOTKEY_MODS.load(Ordering::Relaxed) as u32;
        let old_key = HOTKEY_KEY.load(Ordering::Relaxed) as u32;
        let _ = UnregisterHotKey(Some(main_window), TRANSLATE_HOTKEY);
        let registered = RegisterHotKey(Some(main_window), TRANSLATE_HOTKEY, mods | MOD_NOREPEAT, key).is_ok();
        if !registered {
            let _ = RegisterHotKey(Some(main_window), TRANSLATE_HOTKEY,
                windows::Win32::UI::Input::KeyboardAndMouse::HOT_KEY_MODIFIERS(old_mods) | MOD_NOREPEAT, old_key);
            let message = wide("این میانبر قبلاً توسط برنامهٔ دیگری گرفته شده است؛ میانبر فعلی نگه داشته شد.");
            let _ = MessageBoxW(Some(hwnd), PCWSTR(message.as_ptr()), w!("LingoLumia"), MB_ICONWARNING | MB_OK);
            return;
        }
        HOTKEY_MODS.store(mods.0 as isize, Ordering::Relaxed);
        HOTKEY_KEY.store(key as isize, Ordering::Relaxed);
    }
    let Some(store) = SETTINGS.get() else { return; };
    let Ok(mut config_guard) = store.lock() else { return; };
    config_guard.size = size;
    config_guard.opacity = opacity;
    config_guard.color = color;
    config_guard.text_color = text_color;
    config_guard.background = background;
    config_guard.font = font;
    config_guard.font_size = font_size;
    config_guard.word_font_size = word_size;
    config_guard.primary_font_size = primary_size;
    config_guard.secondary_font_size = secondary_size;
    config_guard.details_font_size = details_size;
    config_guard.hotkey = hotkey;
    config_guard.theme = theme;
    config_guard.style = style;
    config_guard.shape = shape;
    config_guard.startup = checkbox_value(hwnd, SETTINGS_STARTUP);
    config_guard.en_fa = checkbox_value(hwnd, SETTINGS_EN_FA);
    config_guard.fa_en = checkbox_value(hwnd, SETTINGS_FA_EN);
    config_guard.show_pronunciation = checkbox_value(hwnd, SETTINGS_SHOW_PRONUNCIATION);
    config_guard.show_example = checkbox_value(hwnd, SETTINGS_SHOW_EXAMPLE);
    if let Some(dir) = DATA_DIR.get() {
        if let Err(error) = config_guard.save(dir) {
            let message = wide(&format!("ذخیرهٔ تنظیمات انجام نشد: {error}"));
            let _ = MessageBoxW(Some(hwnd), PCWSTR(message.as_ptr()), w!("LingoLumia"), MB_ICONERROR | MB_OK);
            return;
        }
    }
    let config = config_guard.clone();
    drop(config_guard);
    UI_FONT.store(create_ui_font(&config.font, config.font_size).0 as isize, Ordering::Relaxed);
    let colors = resolved_colors(&config);
    let new_brush = unsafe { CreateSolidBrush(COLORREF(to_colorref(colors.1))) };
    let old_brush = EDIT_BRUSH.swap(new_brush.0 as isize, Ordering::Relaxed);
    if old_brush != 0 { let _ = unsafe { DeleteObject(HBRUSH(old_brush as *mut _).into()) }; }
    sync_startup(config.startup);
    if !main_window.0.is_null() {
        let _ = SetWindowPos(main_window, None, config.x, config.y, config.size, config.size, SWP_NOACTIVATE);
        set_badge_opacity(main_window, cached_selection().is_some());
        let _ = InvalidateRect(Some(main_window), None, true);
    }
    let active = HWND(ACTIVE_SEARCH.load(Ordering::Relaxed) as *mut _);
    if !active.0.is_null() {
        set_control_text(active, SEARCH_HOTKEY_LABEL, &format!("میانبر: {}", config.hotkey));
        apply_glass(active);
        reapply_ui_font(active);
        let _ = InvalidateRect(Some(active), None, true);
    }
    let popup = HWND(ACTIVE_POPUP.load(Ordering::Relaxed) as *mut _);
    if !popup.0.is_null() && IsWindow(Some(popup)).as_bool() { apply_popup_font_sizes(popup, &config); }
    let _ = DestroyWindow(hwnd);
}

unsafe fn set_control_text(parent: HWND, id: usize, value: &str) {
    if let Ok(control) = GetDlgItem(Some(parent), id as i32) { set_text(control, value); }
}

unsafe fn set_combo_items(parent: HWND, id: usize, items: &[&str], selected: &str) {
    let Ok(control) = GetDlgItem(Some(parent), id as i32) else { return; };
    let mut selection = 0isize;
    for item in items {
        let text = wide(item);
        let added = SendMessageW(control, 0x0143, Some(WPARAM(0)), Some(LPARAM(text.as_ptr() as isize))).0;
        if item.eq_ignore_ascii_case(selected) { selection = added; }
    }
    let _ = SendMessageW(control, 0x014E, Some(WPARAM(selection as usize)), Some(LPARAM(0)));
}

unsafe fn get_control_text(parent: HWND, id: usize) -> String {
    GetDlgItem(Some(parent), id as i32).map(|control| get_text(control)).unwrap_or_default()
}

unsafe fn run_search(hwnd: HWND) {
    let Ok(input_hwnd) = GetDlgItem(Some(hwnd), SEARCH_INPUT as i32) else { return; };
    let Ok(result_hwnd) = GetDlgItem(Some(hwnd), SEARCH_RESULT as i32) else { return; };
    let query = get_text(input_hwnd);
    let config = current_settings();
    let is_persian = query.chars().any(|character| matches!(character as u32, 0x0600..=0x06ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff));
    set_control_direction(input_hwnd, is_persian, true);
    if (is_persian && !config.fa_en) || (!is_persian && !config.en_fa) {
        set_text(result_hwnd, if is_persian { "ترجمهٔ فارسی به انگلیسی در تنظیمات غیرفعال است." } else { "ترجمهٔ انگلیسی به فارسی در تنظیمات غیرفعال است." });
        return;
    }
    let Some(data_dir) = DATA_DIR.get() else { return; };
    let path = database::database_path(data_dir);
    let result = match database::search(&path, &query) {
        Ok(entries) if entries.is_empty() => lookup_fallback(&path, &query),
        Ok(entries) => entries.into_iter().map(|entry| {
            let mut line = format!("{}  —  {}", entry.headword, entry.meaning);
            if let Some(pos) = entry.part_of_speech { line.push_str(&format!("\n{pos}")); }
            if let Some(ipa) = entry.pronunciation { line.push_str(&format!("\n/{ipa}/")); }
            if let Some(synonyms) = entry.synonyms { line.push_str(&format!("\n\u{0645}\u{062a}\u{0631}\u{0627}\u{062f}\u{0641}: {synonyms}")); }
            line.push_str(&format!("\n\u{0645}\u{0646}\u{0628}\u{0639}: {}\n", entry.source_name));
            line
        }).collect::<Vec<_>>().join("\n"),
        Err(error) => format!("خطا در خواندن دیتابیس: {error}"),
    };
    set_text(result_hwnd, &result);
    let result_is_persian = result.chars().any(|character| matches!(character as u32, 0x0600..=0x06ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff));
    set_control_direction(result_hwnd, result_is_persian, false);
}

unsafe fn set_control_direction(hwnd: HWND, right_to_left: bool, edit_control: bool) {
    let mut style = GetWindowLongW(hwnd, GWL_STYLE);
    style = (style & !0x0003) | if right_to_left { 0x0002 } else { 0 };
    if edit_control { style = (style & !0x0003) | if right_to_left { 0x0002 } else { 0 }; }
    let _ = SetWindowLongW(hwnd, GWL_STYLE, style);
    let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE);
}

unsafe fn copy_result_to_clipboard(hwnd: HWND) {
    let text = get_control_text(hwnd, SEARCH_RESULT);
    if text.trim().is_empty() { return; }
    let status = if capture::write_clipboard_text(hwnd, &text).is_ok() { "نتیجه در کلیپ‌بورد کپی شد." } else { "کپی در کلیپ‌بورد انجام نشد." };
    set_control_text(hwnd, SEARCH_HOTKEY_LABEL, status);
}

fn lookup_fallback(path: &Path, query: &str) -> String {
    let mut translated = Vec::new();
    for token in query.split_whitespace() {
        let word = token.trim_matches(|character: char| !character.is_alphanumeric());
        if word.is_empty() { continue; }
        if let Ok(entries) = database::search(path, word) {
            if let Some(entry) = entries.first() {
                let line = format!("{word}  →  {}", entry.meaning);
                if !translated.contains(&line) { translated.push(line); }
            }
        }
    }
    if translated.is_empty() {
        format!("برای «{}» مدخلی پیدا نشد.\nواژه‌نامهٔ فعلی فقط ۲۰ واژهٔ نمونه دارد.", query.trim())
    } else {
        format!("ترجمهٔ جملهٔ کامل در این نسخه فعال نیست؛ واژه‌های شناخته‌شده:\n{}", translated.join("\n"))
    }
}

unsafe fn paint_badge(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut rect = RECT::default();
    let _ = GetClientRect(hwnd, &mut rect);
    let config = current_settings();
    let (_, background) = resolved_colors(&config);
    let brush = CreateSolidBrush(COLORREF(to_colorref(background)));
    let pen = CreatePen(PS_SOLID, 1, COLORREF(to_colorref(config.color)));
    let old_brush = SelectObject(dc, brush.into());
    let old_pen = SelectObject(dc, pen.into());
    if config.shape.eq_ignore_ascii_case("circle") {
        let _ = Ellipse(dc, 0, 0, rect.right, rect.bottom);
    } else {
        let _ = RoundRect(dc, 0, 0, rect.right, rect.bottom, 14, 14);
    }
    let _ = SelectObject(dc, old_brush);
    let _ = SelectObject(dc, old_pen);
    let _ = DeleteObject(brush.into());
    let _ = DeleteObject(pen.into());
    let inset = ((rect.right - rect.left) / 5).max(2);
    let icon = HICON(APP_ICON.load(Ordering::Relaxed) as *mut _);
    let _ = DrawIconEx(dc, inset, inset, icon, (rect.right - inset * 2).max(1),
        (rect.bottom - inset * 2).max(1), 0, None, DI_NORMAL);
    let _ = EndPaint(hwnd, &ps);
}

unsafe fn apply_glass(hwnd: HWND) {
    let config = current_settings();
    let background = resolved_colors(&config).1;
    let luminance = (((background >> 16) & 0xff) * 299 + ((background >> 8) & 0xff) * 587 + (background & 0xff) * 114) / 1000;
    let dark_mode = if luminance > 128 { 0i32 } else { 1i32 };
    let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE,
        (&dark_mode as *const i32).cast(), std::mem::size_of::<i32>() as u32);
    let corners = DWMWCP_ROUND;
    let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE,
        (&corners as *const DWM_WINDOW_CORNER_PREFERENCE).cast(), std::mem::size_of_val(&corners) as u32);
    let backdrop: DWM_SYSTEMBACKDROP_TYPE = match config.style.as_str() {
        "Classic" => DWMSBT_NONE,
        "Soft" => DWMSBT_MAINWINDOW,
        _ => DWMSBT_TRANSIENTWINDOW,
    };
    let _ = DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE,
        (&backdrop as *const DWM_SYSTEMBACKDROP_TYPE).cast(), std::mem::size_of_val(&backdrop) as u32);
}

unsafe fn control_color(message: u32, wparam: WPARAM) -> LRESULT {
    let hdc = HDC(wparam.0 as *mut _);
    let colors = resolved_colors(&current_settings());
    let _ = SetTextColor(hdc, COLORREF(to_colorref(colors.0)));
    let _ = SetBkColor(hdc, COLORREF(to_colorref(colors.1)));
    if message == WM_CTLCOLORSTATIC { let _ = SetBkMode(hdc, OPAQUE); }
    LRESULT(EDIT_BRUSH.load(Ordering::Relaxed))
}

unsafe fn draw_button(lparam: LPARAM) {
    if lparam.0 == 0 { return; }
    let item = &*(lparam.0 as *const DRAWITEMSTRUCT);
    let id = item.CtlID as usize;
    let config = current_settings();
    let (text_color, background) = resolved_colors(&config);
    let selected_tab = id >= SETTINGS_TAB_GENERAL && id <= SETTINGS_TAB_ABOUT
        && id as isize == SETTINGS_TAB_CURRENT.load(Ordering::Relaxed);
    let primary = id == SEARCH_BUTTON || id == SETTINGS_SAVE || selected_tab;
    let mut fill = if primary { config.color } else { mix_color(background, config.color, 30) };
    if item.itemState.0 & 0x0001 != 0 { fill = mix_color(fill, 0xffffff, 12); }
    if item.itemState.0 & 0x0040 != 0 { fill = mix_color(fill, 0xffffff, 24); }
    if item.itemState.0 & 0x0004 != 0 { fill = mix_color(fill, 0x777777, 35); }
    let brush = CreateSolidBrush(COLORREF(to_colorref(fill)));
    let pen = CreatePen(PS_SOLID, 1, COLORREF(to_colorref(config.color)));
    let old_brush = SelectObject(item.hDC, brush.into());
    let old_pen = SelectObject(item.hDC, pen.into());
    let width = item.rcItem.right - item.rcItem.left;
    let height = item.rcItem.bottom - item.rcItem.top;
    let _ = RoundRect(item.hDC, item.rcItem.left + 1, item.rcItem.top + 1,
        item.rcItem.right - 1, item.rcItem.bottom - 1, 10.min(width / 3), 10.min(height / 3));
    let _ = SelectObject(item.hDC, old_brush);
    let _ = SelectObject(item.hDC, old_pen);
    let _ = DeleteObject(brush.into());
    let _ = DeleteObject(pen.into());
    SetBkMode(item.hDC, TRANSPARENT);
    SetTextColor(item.hDC, COLORREF(to_colorref(if primary { 0xffffff } else { text_color })));
    let mut text = wide(&get_text(item.hwndItem));
    let mut text_rect = item.rcItem;
    let _ = DrawTextW(item.hDC, &mut text, &mut text_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
}

fn mix_color(base: u32, overlay: u32, amount: u32) -> u32 {
    let mix = |shift: u32| {
        let a = (base >> shift) & 0xff;
        let b = (overlay >> shift) & 0xff;
        (a * (100 - amount) + b * amount) / 100
    };
    (mix(16) << 16) | (mix(8) << 8) | mix(0)
}

unsafe fn paint_window_background(wparam: WPARAM) -> LRESULT {
    let hdc = HDC(wparam.0 as *mut _);
    let mut rect = RECT::default();
    let _ = GetClipBox(hdc, &mut rect);
    let brush = HBRUSH(EDIT_BRUSH.load(Ordering::Relaxed) as *mut _);
    let _ = FillRect(hdc, &rect, brush);
    LRESULT(1)
}

fn create_ui_font(face: &str, size: i32) -> HFONT {
    create_ui_font_weight(face, size, FW_NORMAL.0 as i32)
}

fn create_ui_font_weight(face: &str, size: i32, weight: i32) -> HFONT {
    let face = wide(face);
    unsafe {
        CreateFontW(-size.abs(), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32, PCWSTR(face.as_ptr()))
    }
}

unsafe fn apply_ui_font(hwnd: HWND) {
    let font = UI_FONT.load(Ordering::Relaxed);
    if font != 0 {
        let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font as usize)), Some(LPARAM(1)));
    }
}

unsafe fn reapply_ui_font(parent: HWND) {
    let mut child = GetWindow(parent, GW_CHILD).unwrap_or_default();
    while !child.0.is_null() {
        apply_ui_font(child);
        child = GetWindow(child, GW_HWNDNEXT).unwrap_or_default();
    }
}

unsafe fn set_badge_opacity(hwnd: HWND, selected: bool) {
    let opacity = current_settings().opacity;
    let active = selected || HOVERED.with(Cell::get);
    let percent = if active { opacity } else { ((opacity as u16 * 42) / 100).max(18) as u8 };
    let alpha = ((percent as u16 * 255) / 100) as u8;
    let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);
    let _ = InvalidateRect(Some(hwnd), None, true);
}

fn to_colorref(rgb: u32) -> u32 {
    ((rgb & 0x0000ff) << 16) | (rgb & 0x00ff00) | ((rgb >> 16) & 0x0000ff)
}

unsafe fn get_text(hwnd: HWND) -> String {
    let length = GetWindowTextLengthW(hwnd).max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    let read = GetWindowTextW(hwnd, &mut buffer).max(0) as usize;
    String::from_utf16_lossy(&buffer[..read])
}

unsafe fn set_text(hwnd: HWND, value: &str) {
    let text = wide(value);
    let _ = SetWindowTextW(hwnd, PCWSTR(text.as_ptr()));
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

struct ComApartment;

impl ComApartment {
    unsafe fn initialize() -> windows::core::Result<Self> {
        windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED).ok()?;
        Ok(Self)
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        UI_AUTOMATION.with(|slot| { slot.borrow_mut().take(); });
        unsafe { windows::Win32::System::Com::CoUninitialize(); }
    }
}
