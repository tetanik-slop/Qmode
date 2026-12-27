use super::*;
use std::{cell::Cell, os::windows::ffi::OsStrExt, time::Instant};
use windows_sys::Win32::{Graphics::Gdi::*, System::Registry::*};
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
unsafe fn startup(toggle: bool) -> Result<bool, String> {
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    let cmd: Vec<u16> = std::iter::once(34)
        .chain(path.as_os_str().encode_wide())
        .chain([34, 0])
        .collect();
    let key = w(RUN);
    let name = w("QModePublic.PowerTray");
    let mut data = [0u16; 1024];
    let mut len = 2048;
    let e = RegGetValueW(
        HKEY_CURRENT_USER,
        key.as_ptr(),
        name.as_ptr(),
        RRF_RT_REG_SZ,
        nil(),
        data.as_mut_ptr().cast(),
        &mut len,
    );
    if e != ERROR_FILE_NOT_FOUND {
        check(e)?;
    }
    let on = e == 0 && data[..len as usize / 2] == cmd;
    if !toggle {
        return Ok(on);
    }
    if on {
        check(RegDeleteKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
        ))?
    } else {
        if cmd.len() > 260 {
            return Err(crate::lang::pick(
                "Переместите приложение в папку с более коротким путём.",
                "Move the application to a folder with a shorter path.",
            )
            .into());
        }
        check(RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            REG_SZ,
            cmd.as_ptr().cast(),
            (cmd.len() * 2) as u32,
        ))?
    }
    Ok(!on)
}
pub unsafe fn enabled() -> bool {
    startup(false).unwrap_or(false)
}
pub unsafe fn toggle() -> Result<bool, String> {
    startup(true)
}
thread_local! {static STATE:Cell<Option<(HWND,Instant,usize)>>=const{Cell::new(None)};}
unsafe extern "system" fn popup(h: HWND, u: u32, a: usize, b: isize) -> isize {
    match u {
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            if let Some((_, _, i)) = STATE.get() {
                let pixels = if i >= 13 {
                    windows_panel(i == 13)
                } else if i >= 9 {
                    mirror_panel(i - 9)
                } else if i >= 3 {
                    source_panel(i % 3, i >= 6)
                } else {
                    panel(i)
                };
                blit(dc, W, H, &pixels);
            }
            EndPaint(h, &ps);
            0
        }
        WM_TIMER => {
            if let Some((_, start, _)) = STATE.get() {
                let ms = start.elapsed().as_millis() as u64;
                if let Some(delay) = next_frame(ms) {
                    SetLayeredWindowAttributes(h, 0, opacity(ms), LWA_ALPHA);
                    if SetTimer(h, 2, delay, None) == 0 {
                        DestroyWindow(h);
                    }
                } else {
                    DestroyWindow(h);
                }
            }
            0
        }
        WM_DESTROY => {
            STATE.set(None);
            0
        }
        _ => DefWindowProcW(h, u, a, b),
    }
}
pub unsafe fn show(i: usize) {
    if let Some((old, _, _)) = STATE.get() {
        DestroyWindow(old);
    }
    let cls = w("QMode.Popup.11");
    let mut wc: WNDCLASSW = zeroed();
    wc.lpszClassName = cls.as_ptr();
    wc.lpfnWndProc = Some(popup);
    wc.hInstance = GetModuleHandleW(nil());
    RegisterClassW(&wc);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = std::mem::size_of_val(&mi) as _;
    GetMonitorInfoW(
        MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY),
        &mut mi,
    );
    let r = mi.rcWork;
    let (x, y) = position(r.left, r.right, r.bottom);
    let h = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW,
        cls.as_ptr(),
        nil(),
        WS_POPUP,
        x,
        y,
        W as i32,
        72,
        nil(),
        nil(),
        wc.hInstance,
        nil(),
    );
    if h.is_null() {
        return;
    }
    square_corners(h);
    STATE.set(Some((h, Instant::now(), i)));
    SetLayeredWindowAttributes(h, 0, 0, LWA_ALPHA);
    ShowWindow(h, SW_SHOWNOACTIVATE);
    SetWindowPos(
        h,
        HWND_TOPMOST,
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
    UpdateWindow(h);
    if SetTimer(h, 2, 20, None) == 0 {
        DestroyWindow(h);
    }
}

pub unsafe fn blit(dc: HDC, width: usize, height: usize, pixels: &[u32]) {
    assert_eq!(pixels.len(), width * height);
    let mut info: BITMAPINFO = zeroed();
    let header = &mut info.bmiHeader;
    header.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    header.biWidth = width as i32;
    header.biHeight = -(height as i32);
    header.biPlanes = 1;
    header.biBitCount = 32;
    SetDIBitsToDevice(
        dc,
        0,
        0,
        width as u32,
        height as u32,
        0,
        0,
        0,
        height as u32,
        pixels.as_ptr().cast(),
        &info,
        DIB_RGB_COLORS,
    );
}
