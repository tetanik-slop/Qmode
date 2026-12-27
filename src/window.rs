use super::*;
use std::cell::Cell;
use windows_sys::Win32::Graphics::Gdi::*;
#[derive(Clone, Copy)]
struct Saved {
    h: HWND,
    pid: u32,
    style: u32,
    rect: RECT,
}
thread_local! {static OLD:Cell<Option<Saved>>=const{Cell::new(None)};}
unsafe fn active() -> Option<Saved> {
    let saved = OLD.get()?;
    let mut pid = 0;
    GetWindowThreadProcessId(saved.h, &mut pid);
    if pid != saved.pid {
        OLD.set(None);
        None
    } else {
        Some(saved)
    }
}
unsafe fn resize(h: HWND, style: u32, r: RECT) -> bool {
    SetLastError(0);
    if SetWindowLongW(h, GWL_STYLE, style as i32) == 0 && GetLastError() != 0 {
        return false;
    }
    SetWindowPos(
        h,
        nil(),
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        SWP_NOACTIVATE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOOWNERZORDER,
    ) != 0
}
pub unsafe fn restore() {
    if let Some(s) = active() {
        if resize(s.h, s.style, s.rect) {
            OLD.set(None)
        } else {
            alert(crate::lang::pick(
                "Не удалось восстановить окно. Перезапустите игру.",
                "Could not restore the window. Restart the game.",
            ))
        }
    }
}
pub unsafe fn toggle() {
    let h = GetForegroundWindow();
    if let Some(s) = active() {
        if s.h == h {
            restore()
        } else {
            alert(crate::lang::pick("Сначала вернитесь к предыдущему окну и повторите сочетание для окна без рамки для восстановления.", "Return to the previous window and press the borderless shortcut again to restore it."))
        }
        return;
    }
    if h.is_null() || h == GetShellWindow() || h == GetDesktopWindow() {
        return;
    }
    let style = GetWindowLongW(h, GWL_STYLE) as u32;
    if style & WS_CAPTION != WS_CAPTION || IsZoomed(h) != 0 || IsIconic(h) != 0 {
        alert(crate::lang::pick("Сначала выберите оконный режим в игре. Если игра уже без рамки, попробуйте переключить профиль.", "Switch to windowed mode in the game first. If it is already borderless, try switching profiles."));
        return;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid == 0 || pid == std::process::id() {
        return;
    }
    let mut info: MONITORINFO = zeroed();
    info.cbSize = std::mem::size_of_val(&info) as _;
    let mut rect = zeroed();
    if GetWindowRect(h, &mut rect) == 0
        || GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info) == 0
    {
        return;
    }
    OLD.set(Some(Saved {
        h,
        pid,
        style,
        rect,
    }));
    let new_style = (style & !(WS_CAPTION | WS_THICKFRAME)) | WS_POPUP;
    if !resize(h, new_style, info.rcMonitor) {
        if GetWindowLongW(h, GWL_STYLE) as u32 == style {
            OLD.set(None)
        } else {
            restore()
        }
        alert(crate::lang::pick("Windows не разрешила изменить окно. Проверьте, что игра и QMode запущены с одинаковыми правами.", "Windows blocked the window change. Make sure the game and QMode run with the same permissions."));
        return;
    }
    if let Ok(i @ 0..=2) = power(4) {
        overlay::show(i)
    }
}
pub unsafe fn refit() {
    if let Some(s) = active() {
        let mut m: MONITORINFO = zeroed();
        m.cbSize = std::mem::size_of_val(&m) as _;
        if IsIconic(s.h) == 0
            && GetMonitorInfoW(MonitorFromWindow(s.h, MONITOR_DEFAULTTONEAREST), &mut m) != 0
        {
            let r = m.rcMonitor;
            SetWindowPos(
                s.h,
                nil(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
            );
        }
    }
}
