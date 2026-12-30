#![windows_subsystem = "windows"]

use std::{fs, path::PathBuf, process::Command};
use windows::{core::{w, PCWSTR}, Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_ICONINFORMATION, MB_OK}};

const APP: &[u8] = include_bytes!("../../target/release/wordglass.exe");
const LICENSE: &[u8] = include_bytes!("../../data/English-Persian-Dictionary-LICENSE.txt");

fn main() {
    if let Err(error) = install() {
        show(&format!("نصب WordGlass انجام نشد:\n{error}"), MB_ICONERROR);
    }
}

fn install() -> std::io::Result<()> {
    let local = std::env::var_os("LOCALAPPDATA").ok_or_else(|| std::io::Error::other("LOCALAPPDATA در دسترس نیست"))?;
    let app_dir = PathBuf::from(local).join("Programs").join("WordGlass");
    fs::create_dir_all(&app_dir)?;
    let executable = app_dir.join("WordGlass.exe");
    fs::write(&executable, APP)?;
    fs::write(app_dir.join("English-Persian-Dictionary-LICENSE.txt"), LICENSE)?;

    let start_menu = PathBuf::from(std::env::var_os("APPDATA").ok_or_else(|| std::io::Error::other("APPDATA در دسترس نیست"))?)
        .join("Microsoft").join("Windows").join("Start Menu").join("Programs").join("WordGlass.cmd");
    let command = format!("@echo off\r\nstart \"\" \"%LOCALAPPDATA%\\Programs\\WordGlass\\WordGlass.exe\" %*\r\n");
    fs::write(start_menu, command)?;

    if let Err(error) = Command::new(&executable).spawn() {
        show(&format!("نصب انجام شد، اما اجرای برنامه ناموفق بود:\n{error}"), MB_ICONERROR);
        return Ok(());
    }
    show("WordGlass نصب و اجرا شد. میانبر برنامه در منوی Start قرار دارد.", MB_ICONINFORMATION);
    Ok(())
}

fn show(message: &str, icon: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) {
    let text = message.encode_utf16().chain(std::iter::once(0)).collect::<Vec<_>>();
    unsafe { let _ = MessageBoxW(None, PCWSTR(text.as_ptr()), w!("WordGlass Setup"), MB_OK | icon); }
}
