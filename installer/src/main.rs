#![windows_subsystem = "windows"]

use std::{fs, path::PathBuf, process::Command};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::UpdateWindow,
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};

const APP: &[u8] = include_bytes!("../../target/release/lingolumia.exe");
const DICTIONARY_LICENSE: &[u8] = include_bytes!("../../data/English-Persian-Dictionary-LICENSE.txt");
const GPL_LICENSE: &[u8] = include_bytes!("../../LICENSE");
const BACK: usize = 10;
const NEXT: usize = 11;
const CANCEL: usize = 12;
const WELCOME: usize = 20;
const LICENSE_TEXT: usize = 21;
const LICENSE_ACCEPT: usize = 22;
const DESTINATION_LABEL: usize = 30;
const DESTINATION: usize = 31;
const STARTUP: usize = 32;
const STEP_STATUS: usize = 40;
const INSTALLER_CLASS: PCWSTR = w!("LingoLumiaInstallerWindow");
const SS_LEFT: WINDOW_STYLE = WINDOW_STYLE(0);
const SS_RIGHT: WINDOW_STYLE = WINDOW_STYLE(2);
const BS_PUSHBUTTON: WINDOW_STYLE = WINDOW_STYLE(0);
const BS_DEFPUSHBUTTON: WINDOW_STYLE = WINDOW_STYLE(1);
const BS_AUTOCHECKBOX: WINDOW_STYLE = WINDOW_STYLE(3);
const ES_AUTOHSCROLL: WINDOW_STYLE = WINDOW_STYLE(128);
const ES_AUTOVSCROLL: WINDOW_STYLE = WINDOW_STYLE(64);
const ES_LEFT: WINDOW_STYLE = WINDOW_STYLE(0);
const ES_MULTILINE: WINDOW_STYLE = WINDOW_STYLE(4);
const ES_READONLY: WINDOW_STYLE = WINDOW_STYLE(2048);

fn main() {
    if let Err(error) = run() {
        show_error(&format!("اجرای نصب‌کننده ناموفق بود:\n{error}"));
    }
}

fn run() -> windows::core::Result<()> {
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let cursor = LoadCursorW(None, IDC_ARROW)?;
        let icon = LoadIconW(Some(instance), PCWSTR(1 as *const u16)).unwrap_or_default();
        let class = WNDCLASSW {
            hCursor: cursor,
            hIcon: icon,
            hInstance: instance,
            lpszClassName: INSTALLER_CLASS,
            lpfnWndProc: Some(window_proc),
            style: CS_HREDRAW | CS_VREDRAW,
            ..Default::default()
        };
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0), INSTALLER_CLASS, w!("LingoLumia Setup"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            CW_USEDEFAULT, CW_USEDEFAULT, 630, 490, None, None, Some(instance), None,
        )?;
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).into() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        Ok(())
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_CREATE => {
            let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let logo = CreateWindowExW(
                WINDOW_EX_STYLE(0), w!("STATIC"), w!(""),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(0x0000_0003),
                28, 23, 72, 72, Some(hwnd), None, Some(instance), None,
            ).unwrap_or_default();
            let icon = LoadIconW(Some(instance), PCWSTR(1 as *const u16)).unwrap_or_default();
            let _ = SendMessageW(logo, STM_SETIMAGE, Some(WPARAM(1)), Some(LPARAM(icon.0 as isize)));
            add_control(hwnd, w!("STATIC"), w!("LingoLumia Setup"), 122, 30, 450, 34, 0, SS_LEFT);
            add_control(hwnd, w!("STATIC"), w!("نصب مترجم انگلیسی و فارسی"), 122, 66, 450, 28, 0, SS_RIGHT);
            add_control(hwnd, w!("STATIC"), w!(""), 24, 112, 570, 1, 0, SS_LEFT);
            add_control(hwnd, w!("STATIC"), w!(""), 35, 128, 548, 308, WELCOME, SS_RIGHT);
            let license = wide(&String::from_utf8_lossy(GPL_LICENSE));
            add_control(hwnd, w!("EDIT"), PCWSTR(license.as_ptr()), 35, 128, 548, 264, LICENSE_TEXT,
                ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | WS_VSCROLL | WS_BORDER | ES_LEFT);
            add_control(hwnd, w!("BUTTON"), w!("شرایط مجوز GNU GPL نسخهٔ ۲ را می‌پذیرم"), 35, 400, 548, 32,
                LICENSE_ACCEPT, BS_AUTOCHECKBOX | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!("پوشهٔ نصب:"), 350, 160, 233, 30, DESTINATION_LABEL, SS_RIGHT);
            add_control(hwnd, w!("EDIT"), w!(""), 35, 198, 548, 34, DESTINATION, ES_AUTOHSCROLL | ES_LEFT | WS_BORDER | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("اجرای خودکار LingoLumia هنگام ورود به ویندوز"), 285, 254, 298, 34,
                STARTUP, BS_AUTOCHECKBOX | WS_TABSTOP);
            add_control(hwnd, w!("STATIC"), w!(""), 35, 145, 548, 242, STEP_STATUS, SS_RIGHT);
            add_control(hwnd, w!("BUTTON"), w!("قبلی"), 276, 400, 92, 36, BACK, BS_PUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("بعدی"), 380, 400, 100, 36, NEXT, BS_DEFPUSHBUTTON | WS_TABSTOP);
            add_control(hwnd, w!("BUTTON"), w!("لغو"), 492, 400, 92, 36, CANCEL, BS_PUSHBUTTON | WS_TABSTOP);
            let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
            set_text(hwnd, DESTINATION, &format!(r"{local}\Programs\LingoLumia"));
            check(hwnd, STARTUP, true);
            show_page(hwnd, 0);
            LRESULT(0)
        }
        WM_COMMAND => {
            match (wparam.0 & 0xffff) as usize {
                BACK => {
                    let page = page(hwnd);
                    if page > 0 { show_page(hwnd, page - 1); }
                }
                CANCEL => { let _ = DestroyWindow(hwnd); }
                NEXT => {
                    let page = page(hwnd);
                    match page {
                        0 => show_page(hwnd, 1),
                        1 if checked(hwnd, LICENSE_ACCEPT) => show_page(hwnd, 2),
                        1 => show_error("برای ادامه، مجوز GNU GPL نسخهٔ ۲ را بپذیر."),
                        2 => {
                            set_text(hwnd, STEP_STATUS, "در حال نصب فایل‌ها و ساخت میانبرها…");
                            let _ = UpdateWindow(hwnd);
                            match install(hwnd) {
                                Ok(()) => show_page(hwnd, 3),
                                Err(error) => show_error(&format!("نصب انجام نشد:\n{error}")),
                            }
                        }
                        _ => { let _ = DestroyWindow(hwnd); }
                    }
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_CLOSE => { let _ = DestroyWindow(hwnd); LRESULT(0) }
        WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn show_page(hwnd: HWND, page: usize) {
    for id in [WELCOME, LICENSE_TEXT, LICENSE_ACCEPT, DESTINATION_LABEL, DESTINATION, STARTUP, STEP_STATUS, BACK, NEXT, CANCEL] {
        if let Ok(control) = GetDlgItem(Some(hwnd), id as i32) {
            let show = match page {
                0 => id == WELCOME,
                1 => id == LICENSE_TEXT || id == LICENSE_ACCEPT,
                2 => id == DESTINATION_LABEL || id == DESTINATION || id == STARTUP,
                _ => id == STEP_STATUS,
            };
            let _ = ShowWindow(control, if show { SW_SHOW } else { SW_HIDE });
        }
    }
    if let Ok(back) = GetDlgItem(Some(hwnd), BACK as i32) { let _ = ShowWindow(back, if page == 0 { SW_HIDE } else { SW_SHOW }); }
    if let Ok(next) = GetDlgItem(Some(hwnd), NEXT as i32) {
        let _ = SetWindowTextW(next, if page == 2 { w!("نصب") } else if page >= 3 { w!("پایان") } else { w!("بعدی") });
        let _ = ShowWindow(next, SW_SHOW);
    }
    if let Ok(cancel) = GetDlgItem(Some(hwnd), CANCEL as i32) {
        let _ = SetWindowTextW(cancel, if page >= 3 { w!("بستن") } else { w!("لغو") });
        let _ = ShowWindow(cancel, if page >= 3 { SW_HIDE } else { SW_SHOW });
    }
    let body = match page {
        0 => "به راه‌انداز LingoLumia خوش آمدی. این نصب‌کننده برنامه و واژه‌نامهٔ آفلاین را در حساب کاربری فعلی نصب می‌کند. به دسترسی مدیر سیستم یا نصب بستهٔ جانبی نیاز نیست.",
        1 => "مجوز نرم‌افزار را بخوان و برای ادامه گزینهٔ پذیرش را فعال کن.",
        2 => "مسیر نصب و اجرای خودکار را بررسی کن، سپس نصب را بزن. برنامه پس از پایان نصب اجرا می‌شود.",
        _ => "نصب LingoLumia v1.0.2 با موفقیت انجام شد. میانبر برنامه در منوی Start قرار دارد.",
    };
    if page == 0 || page >= 3 { set_text(hwnd, if page == 0 { WELCOME } else { STEP_STATUS }, body); }
}

unsafe fn install(hwnd: HWND) -> std::io::Result<()> {
    let destination = get_text(hwnd, DESTINATION);
    let app_dir = PathBuf::from(destination.trim());
    if app_dir.as_os_str().is_empty() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "مسیر نصب خالی است"));
    }
    fs::create_dir_all(&app_dir)?;
    let executable = app_dir.join("LingoLumia.exe");
    fs::write(&executable, APP)?;
    fs::write(app_dir.join("LingoLumia-GPL-2.0.txt"), GPL_LICENSE)?;
    fs::write(app_dir.join("English-Persian-Dictionary-LICENSE.txt"), DICTIONARY_LICENSE)?;

    let appdata = PathBuf::from(std::env::var_os("APPDATA").ok_or_else(|| std::io::Error::other("APPDATA در دسترس نیست"))?);
    let app_data_dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(|| std::io::Error::other("LOCALAPPDATA در دسترس نیست"))?)
        .join("LingoLumia");
    fs::create_dir_all(&app_data_dir)?;
    let startup_enabled = checked(hwnd, STARTUP);
    fs::write(app_data_dir.join("settings.ini"), format!("startup={startup_enabled}\nen_fa=true\nfa_en=true\n"))?;

    let menu_dir = appdata.join(r"Microsoft\Windows\Start Menu\Programs\LingoLumia");
    fs::create_dir_all(&menu_dir)?;
    fs::write(menu_dir.join("LingoLumia.cmd"), format!("@echo off\r\nstart \"\" \"{}\"\r\n", executable.display()))?;
    let startup_path = appdata.join(r"Microsoft\Windows\Start Menu\Programs\Startup\LingoLumia.cmd");
    if startup_enabled {
        if let Some(parent) = startup_path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&startup_path, format!("@echo off\r\nstart \"\" \"{}\"\r\n", executable.display()))?;
    } else {
        let _ = fs::remove_file(startup_path);
    }
    Command::new(executable).spawn()?;
    Ok(())
}

unsafe fn add_control(parent: HWND, class: PCWSTR, title: PCWSTR, x: i32, y: i32, width: i32, height: i32,
    id: usize, style: WINDOW_STYLE) -> HWND {
    let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
    CreateWindowExW(WINDOW_EX_STYLE(0), class, title, WS_CHILD | WS_VISIBLE | style,
        x, y, width, height, Some(parent), if id == 0 { None } else { Some(HMENU(id as *mut _)) }, Some(instance), None)
        .unwrap_or_default()
}

unsafe fn set_text(hwnd: HWND, id: usize, text: &str) {
    if let Ok(control) = GetDlgItem(Some(hwnd), id as i32) {
        let value = wide(text);
        let _ = SetWindowTextW(control, PCWSTR(value.as_ptr()));
    }
}

unsafe fn get_text(hwnd: HWND, id: usize) -> String {
    let Ok(control) = GetDlgItem(Some(hwnd), id as i32) else { return String::new(); };
    let mut buffer = vec![0u16; 32_768];
    let count = GetWindowTextW(control, &mut buffer);
    String::from_utf16_lossy(&buffer[..count.max(0) as usize])
}

unsafe fn check(hwnd: HWND, id: usize, value: bool) {
    if let Ok(control) = GetDlgItem(Some(hwnd), id as i32) {
        let _ = SendMessageW(control, BM_SETCHECK, Some(WPARAM(if value { 1 } else { 0 })), None);
    }
}

unsafe fn checked(hwnd: HWND, id: usize) -> bool {
    GetDlgItem(Some(hwnd), id as i32)
        .map(|control| SendMessageW(control, BM_GETCHECK, None, None).0 == 1)
        .unwrap_or(false)
}

fn page(hwnd: HWND) -> usize {
    unsafe {
        if let Ok(control) = GetDlgItem(Some(hwnd), STEP_STATUS as i32) {
            if IsWindowVisible(control).as_bool() { return 3; }
        }
        if let Ok(control) = GetDlgItem(Some(hwnd), DESTINATION as i32) {
            if IsWindowVisible(control).as_bool() { return 2; }
        }
        if let Ok(control) = GetDlgItem(Some(hwnd), LICENSE_TEXT as i32) {
            if IsWindowVisible(control).as_bool() { return 1; }
        }
        0
    }
}

fn wide(text: &str) -> Vec<u16> { text.encode_utf16().chain(std::iter::once(0)).collect() }

fn show_error(message: &str) {
    let text = wide(message);
    unsafe { let _ = MessageBoxW(None, PCWSTR(text.as_ptr()), w!("LingoLumia Setup"), MB_OK | MB_ICONERROR); }
}
