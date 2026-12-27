use super::*;
use std::cell::Cell;
use windows_sys::Win32::{Graphics::Gdi::*, UI::Controls::DRAWITEMSTRUCT};
const BG: u32 = 0x141414;
const CARD: u32 = 0x222222;
const WHITE: u32 = 0xf5f5f5;
const DIM: u32 = 0xc0c0c0;
const ACCENT: u32 = 0xf0f0f0;
thread_local! {static TAB:Cell<usize>=const{Cell::new(0)};static FONT:HFONT=unsafe{make(15,400)};}
// Windows releases these private resources when the process exits.
fn face() -> &'static str {
    static FACE: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
    FACE.get_or_init(|| {
        for data in [
            &include_bytes!("../fonts/Play-Regular.ttf")[..],
            &include_bytes!("../fonts/Play-Bold.ttf")[..],
        ] {
            let mut count = 0u32;
            let resource = unsafe {
                AddFontMemResourceEx(
                    data.as_ptr().cast(),
                    data.len() as u32,
                    nil(),
                    &raw mut count,
                )
            };
            if resource.is_null() || count == 0 {
                return "Segoe UI";
            }
        }
        "Play"
    })
}
unsafe fn make(size: i32, weight: i32) -> HFONT {
    CreateFontW(
        -size,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        w(if size <= 13 { "Consolas" } else { face() }).as_ptr(),
    )
}
pub fn font() -> HFONT {
    FONT.with(|v| *v)
}
unsafe fn rect(d: HDC, x: i32, y: i32, width: i32, height: i32, c: u32) {
    let b = GetStockObject(DC_BRUSH);
    SetDCBrushColor(d, c);
    FillRect(
        d,
        &RECT {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        },
        b,
    );
}
unsafe fn text(d: HDC, x: i32, y: i32, size: i32, c: u32, s: &str) {
    let f = make(size, if size >= 17 { 700 } else { 400 });
    let old = SelectObject(d, f);
    SetTextColor(d, c);
    SetBkMode(d, TRANSPARENT as i32);
    let t = w(s);
    TextOutW(d, x, y, t.as_ptr(), t.len() as i32 - 1);
    SelectObject(d, old);
    DeleteObject(f);
}
pub unsafe fn page(h: HWND, n: usize) {
    TAB.set(n);
    for id in (20..28).chain(41..43).chain(50..58) {
        let on = if id >= 50 { n == 0 } else { n == 1 };
        ShowWindow(GetDlgItem(h, id), if on { SW_SHOWNA } else { SW_HIDE });
    }
    ShowWindow(GetDlgItem(h, 71), if n == 2 { SW_SHOWNA } else { SW_HIDE });
    for i in 61..=63 {
        InvalidateRect(GetDlgItem(h, i), nil(), 1);
    }
    InvalidateRect(h, nil(), 0);
}
// Keep the language and reset rows on the same pixel grid.
const FOOTER_BG: u32 = 0x2d2d2d;
unsafe fn footer_label(d: HDC, height: i32, globe: bool, caption: &str) {
    let rows: [u16; 11] = if globe {
        [
            0b00011111000,
            0b00100100100,
            0b01001010010,
            0b10001010001,
            0b10010001001,
            0b11111111111,
            0b10010001001,
            0b10001010001,
            0b01001010010,
            0b00100100100,
            0b00011111000,
        ]
    } else {
        [
            0, 0x100, 0x200, 0x7fe, 0x201, 0x101, 0x001, 0x001, 0x002, 0x1fc, 0,
        ]
    };
    pixel_icon(d, height, rows, WHITE);
    center(d, 48, 0, if globe { 108 } else { 220 }, height, caption);
}

unsafe fn pixel_icon(d: HDC, height: i32, rows: [u16; 11], color: u32) {
    for (i, bits) in rows.into_iter().enumerate() {
        for j in 0..11 {
            if bits & (1 << (10 - j)) != 0 {
                rect(d, 14 + 2 * j, (height - 22) / 2 + 2 * i as i32, 2, 2, color);
            }
        }
    }
}

unsafe fn checkbox(d: HDC, height: i32, checked: bool, bg: u32) {
    let y = (height - 22) / 2;
    rect(d, 14, y, 22, 22, WHITE);
    if checked {
        pixel_icon(
            d,
            height,
            [
                0,
                0,
                0,
                0b00000000100,
                0b00000001100,
                0b00100011000,
                0b00110110000,
                0b00011100000,
                0b00001000000,
                0,
                0,
            ],
            BG,
        );
    } else {
        rect(d, 16, y + 2, 18, 18, bg);
    }
}

thread_local! { static HOVER: Cell<i32> = const { Cell::new(0) }; }

pub unsafe extern "system" fn link_proc(
    h: HWND, u: u32, a: usize, b: isize, _: usize, _: usize,
) -> isize {
    let id = GetDlgCtrlID(h);
    let mut redraw = false;
    match u {
        WM_MOUSEMOVE if HOVER.get() != id => {
            let mut track: TRACKMOUSEEVENT = zeroed();
            track.cbSize = std::mem::size_of_val(&track) as u32;
            track.hwndTrack = h;
            track.dwFlags = TME_LEAVE;
            if TrackMouseEvent(&mut track) != 0 {
                HOVER.set(id);
                redraw = true;
            }
        }
        0x02a3 | WM_NCDESTROY if HOVER.get() == id => { // WM_MOUSELEAVE
            HOVER.set(0);
            redraw = u != WM_NCDESTROY;
        }
        WM_SETFOCUS | WM_KILLFOCUS => redraw = true,
        _ => {}
    }
    if redraw {
        InvalidateRect(h, nil(), 0);
        let area = RECT { left: 400, top: 14, right: 716, bottom: 56 };
        InvalidateRect(GetParent(h), &area, 0);
    }
    DefSubclassProc(h, u, a, b)
}

unsafe fn link_icon(d: HDC, id: usize, color: u32) {
    let rows: [u16; 13] = if id == 73 {
        [
            0b0100000000010,
            0b0111000001110,
            0b0111111111110,
            0b1111111111111,
            0b1111111111111,
            0b1111111111111,
            0b0111111111110,
            0b0011111111100,
            0b1000111110000,
            0b0100111110000,
            0b0011111110000,
            0b0000111110000,
            0b0000111110000,
        ]
    } else {
        [
            0b0001000001000,
            0b0000100010000,
            0b0000111110000,
            0b1001111111001,
            0b0100000000010,
            0b0011110111100,
            0b0011110111100,
            0b1111110111111,
            0b0011110111100,
            0b0011110111100,
            0b0101110111010,
            0b1000111110001,
            0b0000011100000,
        ]
    };
    for (y, row) in rows.iter().enumerate() {
        for x in 0..13 {
            if row & (1 << (12 - x)) != 0 {
                rect(d, 5 + x * 2, 5 + y as i32 * 2, 2, 2, color);
            }
        }
    }
}

pub unsafe fn draw(b: isize) -> isize {
    let a = &*(b as *const DRAWITEMSTRUCT);
    let mut r = a.rcItem;
    let d = a.hDC;
    let id = a.CtlID as usize;
    if a.CtlType == 3 {
        return draw_entry(a);
    }
    if matches!(id, 73 | 74) {
        let active = a.itemState & 1 != 0 || HOVER.get() == id as i32 || GetFocus() == a.hwndItem;
        rect(d, 0, 0, 36, 36, if active { ACCENT } else { CARD });
        link_icon(d, id, if active { BG } else { WHITE });
        return 1;
    }
    let active = id == 61 + TAB.get();
    let reset = id == 31;
    let pressed = a.itemState & 1 != 0;
    let focus = a.itemState & 16 != 0 && a.itemState & 0x200 == 0;
    let bg = if pressed {
        0x535353
    } else if active {
        ACCENT
    } else if focus {
        0x424242
    } else if reset {
        FOOTER_BG
    } else {
        CARD
    };
    rect(d, r.left, r.top, r.right - r.left, r.bottom - r.top, bg);
    if focus && active {
        rect(d, 16, 15, 6, 6, BG);
    }
    let mut t = [0u16; 80];
    let n = GetWindowTextW(a.hwndItem, t.as_mut_ptr(), 80);
    if (57..=59).contains(&id) {
        let checked = match id {
            57 => settings::auto(),
            58 => settings::cable(),
            _ => settings::startup_enabled(),
        };
        checkbox(d, r.bottom, checked, bg);
        center(
            d,
            48,
            0,
            r.right - 60,
            r.bottom,
            &String::from_utf16_lossy(&t[..n as usize]),
        );
        return 1;
    }
    if reset {
        footer_label(
            d,
            r.bottom,
            false,
            &String::from_utf16_lossy(&t[..n as usize]),
        );
        return 1;
    }
    let old = SelectObject(d, font());
    SetBkMode(d, TRANSPARENT as i32);
    SetTextColor(d, if active && !pressed { BG } else { WHITE });
    DrawTextW(
        d,
        t.as_ptr(),
        n,
        &mut r,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    SelectObject(d, old);
    1
}
pub unsafe fn paint(h: HWND) {
    let mut ps = zeroed();
    let d = BeginPaint(h, &mut ps);
    rect(d, 0, 0, 828, 568, BG);
    text(d, 28, 19, 28, WHITE, "QMode");
    text(d, 136, 30, 13, DIM, "1.0 BETA 1");
    let link = match HOVER.get() {
        0 => GetDlgCtrlID(GetFocus()),
        id => id,
    };
    let caption = match link {
        73 => crate::lang::pick("Проект на GitHub", "View on GitHub"),
        74 => crate::lang::pick("Сообщить об ошибке", "Report a bug"),
        _ => "made by Tetanik-slop",
    };
    text(d, 704 - 8 * caption.chars().count() as i32, 27, 13, DIM, caption);
    for x in (28..800).step_by(12) {
        rect(d, x, 444, (800 - x).min(8), 1, 0x606060);
    }
    match TAB.get() {
        0 => {
            for (x, t) in [
                (44, crate::lang::pick("ПРОФИЛЬ", "PROFILE")),
                (244, crate::lang::pick("ЛИМИТ ЧАСТОТЫ", "FREQUENCY LIMIT")),
                (396, crate::lang::pick("ТУРБОРЕЖИМ", "TURBO BOOST")),
            ] {
                text(d, x, 126, 13, DIM, t)
            }
            for i in 0..3 {
                let y = 152 + 76 * i as i32;
                rect(d, 28, y, 772, 68, CARD);
                for a in -6..=6 {
                    for b in -6..=6 {
                        if dot(i, a, b) == Some(WHITE) || dot(i, a, b) == Some(0xffffff) {
                            rect(d, 62 + 3 * a, y + 33 + 3 * b, 2, 2, WHITE)
                        }
                    }
                }
                center(d, 92, y, 148, 68, titles()[i]);
            }
        }
        1 => {
            for (x, label) in [
                (44, crate::lang::pick("ДЕЙСТВИЕ", "ACTION")),
                (
                    settings::KEY_COLUMNS[0],
                    crate::lang::pick("МОДИФИКАТОР", "MODIFIER"),
                ),
                (
                    settings::KEY_COLUMNS[1],
                    crate::lang::pick("КЛАВИША", "KEY"),
                ),
            ] {
                text(d, x, 126, 13, DIM, label);
            }
            for (i, t) in [
                crate::lang::pick("Сменить профиль", "Switch profile"),
                crate::lang::pick("Игра без рамки", "Borderless game window"),
                crate::lang::pick("Сменить разрешение", "Switch resolution"),
                crate::lang::pick("Частота CPU", "CPU frequency"),
            ]
            .iter()
            .enumerate()
            {
                let y = settings::key_row(i as i32);
                rect(d, 28, y, 772, 44, CARD);
                text(d, 44, y + 12, 16, WHITE, t)
            }
            let y = settings::key_row(4);
            rect(d, 28, y, 772, 44, CARD);
            text(
                d,
                44,
                y + 12,
                16,
                WHITE,
                crate::lang::pick("Основной экран", "Main display"),
            );
            center(d, 544, y, 24, 44, "↔");
            text(
                d,
                28,
                414,
                15,
                DIM,
                crate::lang::pick(
                    "Выберите два разрешения для переключения горячей клавишей.",
                    "Choose two resolutions to switch between using the shortcut.",
                ),
            );
        }
        _ => {
            let section = SendMessageW(GetDlgItem(h, 71), CB_GETCURSEL, 0, 0).max(0) as usize;
            let rows = help::sections(section);
            let pitch = help::HEIGHT / rows.len() as i32;
            for (i, &(title, body)) in rows.iter().enumerate() {
                let y = help::TOP + pitch * i as i32;
                let number = if section == 2 { i } else { i + 1 };
                text(d, 28, y + 2, 13, DIM, &format!("{number:02}"));
                text(d, 60, y, 17, WHITE, title);
                for (j, line) in body.lines().enumerate() {
                    text(d, 60, y + 19 + j as i32 * 18, 15, DIM, line);
                }
            }
        }
    }
    EndPaint(h, &ps);
}
pub unsafe fn list_color(d: HDC) -> isize {
    SetTextColor(d, WHITE);
    SetBkColor(d, 0x292929);
    thread_local! {static BRUSH:HBRUSH=unsafe{CreateSolidBrush(0x292929)};}
    BRUSH.with(|v| *v as isize)
}
unsafe fn entry(h: HWND, d: HDC, index: usize, mut r: RECT, selected: bool, field: bool) {
    let width = r.right - r.left;
    let height = r.bottom - r.top;
    let language = field && GetDlgCtrlID(h) == 72;
    let bg = if language {
        if selected {
            0x424242
        } else {
            FOOTER_BG
        }
    } else if selected {
        0x494949
    } else if field {
        0x303030
    } else {
        0x292929
    };
    rect(d, r.left, r.top, width, height, bg);
    if field {
        let x = r.right - 18;
        let y = r.top + height / 2 - 2;
        for i in 0..5 {
            rect(d, x + i, y + i, 2, 2, DIM);
            rect(d, x + 8 - i, y + i, 2, 2, DIM)
        }
        r.right -= 27;
    }
    if language {
        footer_label(d, height, true, crate::lang::pick("Язык", "Language"));
    }
    if field && GetDlgCtrlID(h) == 56 && !settings::auto() {
        text(
            d,
            11,
            (height - 19) / 2,
            15,
            DIM,
            crate::lang::pick("Управляет Windows", "Managed by Windows"),
        );
        return;
    }
    let len = SendMessageW(h, CB_GETLBTEXTLEN, index, 0);
    let mut buf = [0u16; 256];
    let n = if (0..255).contains(&len) {
        SendMessageW(h, CB_GETLBTEXT, index, buf.as_mut_ptr() as isize) as i32
    } else {
        buf[0] = 0x2014;
        1
    };
    let old = SelectObject(d, font());
    SetTextColor(d, WHITE);
    SetBkMode(d, TRANSPARENT as i32);
    if language {
        r.left += 156;
        r.right -= 7;
        SetTextColor(d, 0xd5d5d5);
    } else {
        r.left += 11;
    }
    DrawTextW(
        d,
        buf.as_ptr(),
        n,
        &mut r,
        DT_SINGLELINE
            | DT_VCENTER
            | DT_END_ELLIPSIS
            | DT_NOPREFIX
            | if language { DT_RIGHT } else { DT_LEFT },
    );
    SelectObject(d, old);
}
unsafe fn draw_entry(a: &DRAWITEMSTRUCT) -> isize {
    entry(
        a.hwndItem,
        a.hDC,
        a.itemID as usize,
        a.rcItem,
        a.itemState & 1 != 0,
        a.itemState & 0x1000 != 0,
    );
    1
}
pub unsafe extern "system" fn combo_proc(
    h: HWND,
    u: u32,
    a: usize,
    b: isize,
    _: usize,
    _: usize,
) -> isize {
    match u {
        WM_ERASEBKGND => 1,
        WM_CTLCOLORLISTBOX => list_color(a as _),
        WM_PAINT | WM_PRINTCLIENT => {
            let mut ps = zeroed();
            let d = if u == WM_PAINT {
                BeginPaint(h, &mut ps)
            } else {
                a as HDC
            };
            let mut r = zeroed();
            GetClientRect(h, &mut r);
            entry(
                h,
                d,
                SendMessageW(h, CB_GETCURSEL, 0, 0) as usize,
                r,
                GetFocus() == h,
                true,
            );
            if u == WM_PAINT {
                EndPaint(h, &ps);
            }
            0
        }
        _ => {
            let result = DefSubclassProc(h, u, a, b);
            if matches!(
                u,
                WM_SETFOCUS
                    | WM_KILLFOCUS
                    | CB_SETCURSEL
                    | WM_KEYUP
                    | WM_LBUTTONUP
                    | CB_SHOWDROPDOWN
                    | WM_MOUSEWHEEL
            ) {
                InvalidateRect(h, nil(), 0);
            }
            result
        }
    }
}
unsafe fn center(d: HDC, x: i32, y: i32, width: i32, height: i32, s: &str) {
    let mut r = RECT {
        left: x,
        top: y,
        right: x + width,
        bottom: y + height,
    };
    let old = SelectObject(d, font());
    SetTextColor(d, WHITE);
    SetBkMode(d, TRANSPARENT as i32);
    DrawTextW(
        d,
        w(s).as_ptr(),
        -1,
        &mut r,
        DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );
    SelectObject(d, old);
}
