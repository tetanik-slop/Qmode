use super::*;
use std::cell::Cell;
use windows_sys::Win32::Graphics::Gdi::*;
pub type Modes = [(u32, u32); 2];
pub const DEFAULTS: Modes = [(1920, 1200), (2560, 1600)];
thread_local! {static RES:Cell<Modes>=const{Cell::new(DEFAULTS)};}
pub fn get() -> Modes {
    RES.get()
}
pub fn set(r: Modes) {
    RES.set(r)
}
pub fn load(s: &str) {
    let t: Vec<_> = s
        .split_whitespace()
        .skip(8)
        .take(4)
        .filter_map(|n| n.parse::<u32>().ok())
        .collect();
    if let [x, y, a, b] = t[..] {
        if t.iter().all(|v| (200..=32768).contains(v)) && (x, y) != (a, b) {
            set([(x, y), (a, b)])
        }
    }
}
unsafe fn query(n: u32) -> Option<DEVMODEW> {
    let mut m: DEVMODEW = zeroed();
    m.dmSize = std::mem::size_of_val(&m) as u16;
    (EnumDisplaySettingsW(nil(), n, &mut m) != 0).then_some(m)
}
pub unsafe fn available() -> Vec<(u32, u32)> {
    let mut v = vec![];
    let mut n = 0;
    while let Some(m) = query(n) {
        if m.dmBitsPerPel == 32 {
            v.push((m.dmPelsWidth, m.dmPelsHeight))
        }
        n += 1
    }
    v.sort();
    v.dedup();
    v
}
pub unsafe fn toggle() {
    let Some(mut m) = query(ENUM_CURRENT_SETTINGS) else {
        alert(crate::lang::pick(
            "Не удалось прочитать режим основного экрана.",
            "Could not read the current display mode.",
        ));
        return;
    };
    let pair = get();
    let current = (m.dmPelsWidth, m.dmPelsHeight);
    let dest = pair[(current == pair[0]) as usize];
    if !available().contains(&dest) {
        alert(crate::lang::pick(
            "Разрешение недоступно. Выберите два режима из списка в настройках QMode.",
            "Resolution unavailable. Choose two supported resolutions in QMode settings.",
        ));
        return;
    }
    (m.dmPelsWidth, m.dmPelsHeight) = dest;
    m.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY | DM_BITSPERPEL;
    if ChangeDisplaySettingsW(&m, CDS_TEST) != DISP_CHANGE_SUCCESSFUL {
        m.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT;
    }
    if ChangeDisplaySettingsW(&m, CDS_TEST) != DISP_CHANGE_SUCCESSFUL
        || ChangeDisplaySettingsW(&m, CDS_FULLSCREEN) != DISP_CHANGE_SUCCESSFUL
    {
        alert(crate::lang::pick(
            "Windows отклонила смену разрешения. Попробуйте на рабочем столе.",
            "Windows rejected the resolution change. Try again on the desktop.",
        ));
        return;
    }
    monitor::reposition();
    window::refit();
}
