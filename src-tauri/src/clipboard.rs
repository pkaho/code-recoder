/// 即时写入 Windows 系统剪贴板（CF_UNICODETEXT），保证程序退出/失焦后仍可粘贴。
/// 失败返回 false，由调用方终止「复制即标记」流程。
pub fn set_clipboard_text(text: &str) -> bool {
    #[cfg(not(windows))]
    {
        let _ = text;
        false
    }
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{HANDLE, HGLOBAL};
        use windows::Win32::System::DataExchange::{
            CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
        };
        use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

        unsafe {
            let units: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = units.len() * 2;
            let hmem: HGLOBAL = match GlobalAlloc(GMEM_MOVEABLE, bytes) {
                Ok(h) => h,
                Err(_) => return false,
            };
            let ptr = GlobalLock(hmem);
            if ptr.is_null() {
                return false;
            }
            std::ptr::copy_nonoverlapping(units.as_ptr(), ptr as *mut u16, units.len());
            let _ = GlobalUnlock(hmem);

            if !OpenClipboard(None).is_ok() {
                return false;
            }
            let ok = EmptyClipboard().is_ok()
                && SetClipboardData(13, Some(HANDLE(hmem.0))).is_ok(); // CF_UNICODETEXT = 13
            let _ = CloseClipboard();
            ok
        }
    }
}
