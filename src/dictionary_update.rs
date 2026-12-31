use std::{path::Path, time::{Duration, SystemTime, UNIX_EPOCH}};
use windows::{core::{w, PCWSTR}, Win32::Networking::WinInet::*};

const RELEASE_API: &str = "https://api.github.com/repos/shahabahreini/English-Persian-Dictionary/releases/latest";
const MAX_API_BYTES: usize = 2 * 1024 * 1024;
const MAX_TSV_BYTES: usize = 48 * 1024 * 1024;
const CHECK_INTERVAL: Duration = Duration::from_secs(7 * 24 * 60 * 60);

pub enum UpdateOutcome { Updated(String), Current(String) }

pub fn should_check_automatically(data_dir: &Path) -> bool {
    let Ok(value) = std::fs::read_to_string(data_dir.join("dictionary-last-check.txt")) else { return true; };
    let Ok(last) = value.trim().parse::<u64>() else { return true; };
    now_seconds().saturating_sub(last) >= CHECK_INTERVAL.as_secs()
}

pub fn mark_check_attempt(data_dir: &Path) {
    let _ = std::fs::write(data_dir.join("dictionary-last-check.txt"), now_seconds().to_string());
}

pub fn check_latest_and_update(data_dir: &Path) -> Result<UpdateOutcome, String> {
    let release = String::from_utf8(request(RELEASE_API, MAX_API_BYTES)?)
        .map_err(|_| "پاسخ مخزن واژه‌نامه UTF-8 معتبر نیست.".to_owned())?;
    let tag = json_strings(&release, "tag_name").into_iter().next()
        .ok_or_else(|| "نسخهٔ تازه در پاسخ مخزن پیدا نشد.".to_owned())?;
    let current = crate::database::current_source_version(&crate::database::database_path(data_dir));
    if current.as_ref().is_some_and(|installed| !crate::database::is_version_newer(&tag, installed)) {
        return Ok(UpdateOutcome::Current(current.unwrap_or(tag)));
    }
    let asset = json_strings(&release, "browser_download_url").into_iter()
        .find(|url| url.split('?').next().unwrap_or(url).ends_with(".tsv"))
        .ok_or_else(|| "فایل TSV واژه‌نامه در Release تازه پیدا نشد.".to_owned())?;
    if !asset.starts_with("https://github.com/shahabahreini/English-Persian-Dictionary/releases/download/") {
        return Err("نشانی دانلود خارج از مخزن ثابت واژه‌نامه است.".into());
    }
    let tsv = request(&asset, MAX_TSV_BYTES)?;
    let path = crate::database::ensure_dictionary_version(data_dir, &tsv, &tag)?;
    let _ = path;
    Ok(UpdateOutcome::Updated(tag))
}

fn now_seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn json_strings(document: &str, key: &str) -> Vec<String> {
    let marker = format!("\"{key}\"");
    let bytes = document.as_bytes();
    let mut values = Vec::new();
    let mut search_from = 0;
    while let Some(relative) = document[search_from..].find(&marker) {
        let mut index = search_from + relative + marker.len();
        while index < bytes.len() && bytes[index].is_ascii_whitespace() { index += 1; }
        if index >= bytes.len() || bytes[index] != b':' { search_from = index.saturating_add(1); continue; }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() { index += 1; }
        if index >= bytes.len() || bytes[index] != b'"' { search_from = index.saturating_add(1); continue; }
        index += 1;
        let mut output = Vec::new();
        let mut closed = false;
        while index < bytes.len() {
            match bytes[index] {
                b'"' => { closed = true; index += 1; break; }
                b'\\' if index + 1 < bytes.len() => {
                    index += 1;
                    match bytes[index] {
                        b'/' => output.push(b'/'), b'"' => output.push(b'"'), b'\\' => output.push(b'\\'),
                        b'n' => output.push(b'\n'), b'r' => output.push(b'\r'), b't' => output.push(b'\t'),
                        escaped => output.push(escaped),
                    }
                }
                byte => output.push(byte),
            }
            index += 1;
        }
        if closed { values.push(String::from_utf8_lossy(&output).into_owned()); }
        search_from = index;
    }
    values
}

fn request(url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    unsafe {
        let agent = InternetOpenW(w!("LingoLumia/1.0"), INTERNET_OPEN_TYPE_PRECONFIG.0, PCWSTR::null(), PCWSTR::null(), 0);
        if agent.is_null() { return Err("ارتباط امن با مخزن واژه‌نامه آغاز نشد.".into()); }
        let result = (|| {
            let wide_url = url.encode_utf16().chain(std::iter::once(0)).collect::<Vec<_>>();
            let flags = INTERNET_FLAG_RELOAD | INTERNET_FLAG_SECURE | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_NO_COOKIES;
            let handle = InternetOpenUrlW(agent, PCWSTR(wide_url.as_ptr()), None, flags, None);
            if handle.is_null() { return Err("دریافت فایل از مخزن واژه‌نامه ناموفق بود.".into()); }
            let response = (|| {
                let mut result = Vec::new();
                let mut buffer = [0u8; 32 * 1024];
                loop {
                    let mut read = 0u32;
                    InternetReadFile(handle, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut read)
                        .map_err(|_| "خواندن پاسخ مخزن واژه‌نامه ناموفق بود.".to_owned())?;
                    if read == 0 { break; }
                    if result.len().saturating_add(read as usize) > max_bytes {
                        return Err("فایل دریافتی از اندازهٔ مجاز بزرگ‌تر است.".into());
                    }
                    result.extend_from_slice(&buffer[..read as usize]);
                }
                Ok(result)
            })();
            let _ = InternetCloseHandle(handle);
            response
        })();
        let _ = InternetCloseHandle(agent);
        result
    }
}
