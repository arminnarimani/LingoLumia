use windows::{
    core::Interface,
    Win32::{
        Foundation::{HANDLE, HGLOBAL, HWND},
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard, SetClipboardData},
            Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE, GMEM_ZEROINIT},
            Ole::{OleGetClipboard, OleSetClipboard, SafeArrayAccessData, SafeArrayDestroy, SafeArrayUnaccessData},
        },
        UI::{
            Accessibility::{IUIAutomation, IUIAutomationTextPattern, UIA_TextPatternId},
            Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_C, VK_CONTROL},
            WindowsAndMessaging::GetAncestor,
        },
    },
};

pub enum CaptureError { FocusChanged, SelectionUnavailable, SelectionEmpty, ReadFailed, ClipboardCannotRestore, ClipboardRestoreFailed }

enum ClipboardSnapshot {
    Ole(windows::Win32::System::Com::IDataObject, Option<Vec<u8>>),
    Unicode(Option<Vec<u8>>),
}

impl CaptureError {
    pub fn message(&self) -> &'static str {
        match self {
            Self::FocusChanged => "فوکوس روی کنترل متن در برنامهٔ بیرونی تأیید نشد؛ متن خوانده نشد.",
            Self::SelectionUnavailable => "این بخش از برنامه انتخاب متن را از طریق دسترس‌پذیری ویندوز ارائه نمی‌کند.",
            Self::SelectionEmpty => "متنی انتخاب نشده است.",
            Self::ReadFailed => "خواندن متن انتخاب‌شده ناموفق بود؛ ورودی دستی را وارد کنید.",
            Self::ClipboardCannotRestore => "کلیپ‌بورد فعلی قالبی غیرمتنی دارد یا قابل بازگردانی نیست؛ برای حفظ آن تغییری ندادم.",
            Self::ClipboardRestoreFailed => "متن خوانده شد، اما بازگرداندن متن قبلی کلیپ‌بورد ناموفق بود.",
        }
    }
}

pub unsafe fn copy_selected_text(owner: HWND) -> Result<String, CaptureError> {
    let previous = match OleGetClipboard() {
        Ok(data) => ClipboardSnapshot::Ole(data, snapshot_clipboard_text(owner, false)?),
        Err(_) => ClipboardSnapshot::Unicode(snapshot_unicode_clipboard(owner)?),
    };
    let previous_text = match &previous {
        ClipboardSnapshot::Unicode(text) => text.as_ref(),
        ClipboardSnapshot::Ole(_, text) => text.as_ref(),
    };
    let backup = match previous_text {
        Some(bytes) => {
            let memory = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes.len())
                .map_err(|_| CaptureError::ClipboardCannotRestore)?;
            let pointer = GlobalLock(memory).cast::<u8>();
            if pointer.is_null() { return Err(CaptureError::ClipboardCannotRestore); }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer, bytes.len());
            let _ = GlobalUnlock(memory);
            Some(memory)
        }
        None => None,
    };
    let before = GetClipboardSequenceNumber();
    let keys = [
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_CONTROL, ..Default::default() } } },
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_C, ..Default::default() } } },
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_C, dwFlags: KEYEVENTF_KEYUP, ..Default::default() } } },
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_CONTROL, dwFlags: KEYEVENTF_KEYUP, ..Default::default() } } },
    ];
    let sent = SendInput(&keys, std::mem::size_of::<INPUT>() as i32) == keys.len() as u32;
    let copied_text = if sent {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(650);
        loop {
            if GetClipboardSequenceNumber() != before {
                if let Some(text) = read_unicode_text(owner) { break Some(text); }
            }
            if std::time::Instant::now() >= deadline { break None; }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    } else { None };
    let restored = restore_clipboard(owner, previous, backup);
    if restored.is_err() { return Err(CaptureError::ClipboardRestoreFailed); }
    if !sent { return Err(CaptureError::ReadFailed); }
    copied_text.ok_or(CaptureError::SelectionEmpty)
}

pub unsafe fn write_clipboard_text(owner: HWND, text: &str) -> Result<(), CaptureError> {
    let bytes = text.encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_le_bytes).collect::<Vec<_>>();
    let memory = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes.len())
        .map_err(|_| CaptureError::ClipboardRestoreFailed)?;
    let pointer = GlobalLock(memory).cast::<u8>();
    if pointer.is_null() { return Err(CaptureError::ClipboardRestoreFailed); }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer, bytes.len());
    let _ = GlobalUnlock(memory);
    OpenClipboard(Some(owner)).map_err(|_| CaptureError::ClipboardRestoreFailed)?;
    let result = (|| {
        EmptyClipboard().map_err(|_| CaptureError::ClipboardRestoreFailed)?;
        SetClipboardData(13, Some(HANDLE(memory.0))).map_err(|_| CaptureError::ClipboardRestoreFailed)?;
        Ok(())
    })();
    let _ = CloseClipboard();
    result
}

unsafe fn snapshot_unicode_clipboard(owner: HWND) -> Result<Option<Vec<u8>>, CaptureError> {
    snapshot_clipboard_text(owner, true)
}

unsafe fn snapshot_clipboard_text(owner: HWND, require_unicode_only: bool) -> Result<Option<Vec<u8>>, CaptureError> {
    OpenClipboard(Some(owner)).map_err(|_| CaptureError::ClipboardCannotRestore)?;
    let result = (|| {
        let mut format = 0;
        let mut has_unicode = false;
        loop {
            format = EnumClipboardFormats(format);
            if format == 0 { break; }
            if format == 13 { has_unicode = true; }
            else if require_unicode_only { return Err(CaptureError::ClipboardCannotRestore); }
        }
        if !has_unicode { return Ok(None); }
        let text = {
            let handle = GetClipboardData(13).map_err(|_| CaptureError::ClipboardCannotRestore)?;
            let memory = HGLOBAL(handle.0);
            let size = GlobalSize(memory);
            if size == 0 || size > 16 * 1024 * 1024 { return Err(CaptureError::ClipboardCannotRestore); }
            let pointer = GlobalLock(memory).cast::<u8>();
            if pointer.is_null() { return Err(CaptureError::ClipboardCannotRestore); }
            let bytes = std::slice::from_raw_parts(pointer, size).to_vec();
            let _ = GlobalUnlock(memory);
            bytes
        };
        Ok(Some(text))
    })();
    let _ = CloseClipboard();
    result
}

unsafe fn read_unicode_text(owner: HWND) -> Option<String> {
    OpenClipboard(Some(owner)).ok()?;
    let result = (|| {
        let handle = GetClipboardData(13).ok()?; // CF_UNICODETEXT
        let memory = HGLOBAL(handle.0);
        let pointer = GlobalLock(memory).cast::<u16>();
        if pointer.is_null() { return None; }
        let units = (GlobalSize(memory) / 2).min(8192);
        let slice = std::slice::from_raw_parts(pointer, units);
        let length = slice.iter().position(|unit| *unit == 0).unwrap_or(units);
        let text = String::from_utf16_lossy(&slice[..length]).trim().to_owned();
        let _ = GlobalUnlock(memory);
        (!text.is_empty()).then_some(text)
    })();
    let _ = CloseClipboard();
    result
}

unsafe fn restore_clipboard(owner: HWND, previous: ClipboardSnapshot, backup: Option<HGLOBAL>) -> Result<(), CaptureError> {
    match previous {
        ClipboardSnapshot::Ole(data, text) => {
            if OleSetClipboard(&data).is_ok() { return Ok(()); }
            if text.is_some() { return restore_unicode_clipboard(owner, backup); }
            Err(CaptureError::ClipboardRestoreFailed)
        }
        ClipboardSnapshot::Unicode(_) => restore_unicode_clipboard(owner, backup),
    }
}

unsafe fn restore_unicode_clipboard(owner: HWND, backup: Option<HGLOBAL>) -> Result<(), CaptureError> {
    let mut opened = false;
    for _ in 0..8 {
        if OpenClipboard(Some(owner)).is_ok() { opened = true; break; }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    if !opened { return Err(CaptureError::ClipboardRestoreFailed); }
    let result = (|| {
        EmptyClipboard().map_err(|_| CaptureError::ClipboardRestoreFailed)?;
        if let Some(memory) = backup {
            SetClipboardData(13, Some(HANDLE(memory.0))).map_err(|_| CaptureError::ClipboardRestoreFailed)?;
        }
        Ok(())
    })();
    let _ = CloseClipboard();
    result
}

pub unsafe fn selected_text(automation: &IUIAutomation, foreground: HWND, focused_before_hotkey: HWND, own_window: HWND) -> Result<String, CaptureError> {
    selected_text_with_bounds(automation, foreground, focused_before_hotkey, own_window).map(|(text, _)| text)
}

pub unsafe fn selected_text_with_bounds(automation: &IUIAutomation, foreground: HWND, focused_before_hotkey: HWND, own_window: HWND) -> Result<(String, Option<windows::Win32::Foundation::RECT>), CaptureError> {
    if foreground.0.is_null() || foreground == own_window || focused_before_hotkey.0.is_null() {
        return Err(CaptureError::FocusChanged);
    }
    if GetAncestor(focused_before_hotkey, windows::Win32::UI::WindowsAndMessaging::GA_ROOT) != foreground {
        return Err(CaptureError::FocusChanged);
    }
    let mut element = automation.GetFocusedElement().map_err(|_| CaptureError::SelectionUnavailable)?;
    let native = element.CurrentNativeWindowHandle().map_err(|_| CaptureError::ReadFailed)?;
    if native.0.is_null() || GetAncestor(native, windows::Win32::UI::WindowsAndMessaging::GA_ROOT) != foreground {
        return Err(CaptureError::FocusChanged);
    }
    let walker = automation.ControlViewWalker().map_err(|_| CaptureError::SelectionUnavailable)?;
    for _ in 0..12 {
        if let Ok(unknown) = element.GetCurrentPattern(UIA_TextPatternId) {
            if let Ok(pattern) = unknown.cast::<IUIAutomationTextPattern>() {
                if let Ok(ranges) = pattern.GetSelection() {
                    let count = ranges.Length().map_err(|_| CaptureError::ReadFailed)?;
                    if count > 0 {
                        let mut text = String::new();
                        let mut bounds: Option<(f64, f64, f64, f64)> = None;
                        for index in 0..count.min(16) {
                            let range = ranges.GetElement(index).map_err(|_| CaptureError::ReadFailed)?;
                            let part = range.GetText(8192).map_err(|_| CaptureError::ReadFailed)?.display().to_string();
                            if !part.is_empty() {
                                if !text.is_empty() { text.push(' '); }
                                text.push_str(&part);
                            }
                            if let Ok(array) = range.GetBoundingRectangles() {
                                if !array.is_null() {
                                    let mut data = std::ptr::null_mut();
                                    if SafeArrayAccessData(array, &mut data).is_ok() && !data.is_null() {
                                        let length = (*array).rgsabound[0].cElements as usize;
                                        let values = std::slice::from_raw_parts(data.cast::<f64>(), length);
                                        for rect in values.chunks_exact(4) {
                                            if rect[2] <= 0.0 || rect[3] <= 0.0 { continue; }
                                            bounds = Some(match bounds {
                                                Some((left, top, right, bottom)) => (left.min(rect[0]), top.min(rect[1]), right.max(rect[0] + rect[2]), bottom.max(rect[1] + rect[3])),
                                                None => (rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]),
                                            });
                                        }
                                        let _ = SafeArrayUnaccessData(array);
                                    }
                                    let _ = SafeArrayDestroy(array);
                                }
                            }
                            if text.chars().count() > 8192 { return Err(CaptureError::ReadFailed); }
                        }
                        if !text.trim().is_empty() {
                            let rect = bounds.map(|(left, top, right, bottom)| windows::Win32::Foundation::RECT {
                                left: left.round() as i32, top: top.round() as i32,
                                right: right.round() as i32, bottom: bottom.round() as i32,
                            });
                            return Ok((text.trim().to_owned(), rect));
                        }
                    }
                }
            }
        }
        let Ok(parent) = walker.GetParentElement(&element) else { break; };
        let parent_native = parent.CurrentNativeWindowHandle().unwrap_or_default();
        if !parent_native.0.is_null() && GetAncestor(parent_native, windows::Win32::UI::WindowsAndMessaging::GA_ROOT) != foreground {
            break;
        }
        element = parent;
    }
    let _ = focused_before_hotkey;
    Err(CaptureError::SelectionUnavailable)
}
