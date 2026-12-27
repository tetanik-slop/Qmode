#![windows_subsystem = "windows"]
mod lang;
macro_rules! local_format {
    ($ru:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if crate::lang::russian() { format!($ru $(, $arg)*) }
        else { format!($en $(, $arg)*) }
    }
}
mod battery;
mod display;
mod frequency;
mod help;
mod keys;
mod monitor;
mod overlay;
mod settings;
mod ui;
mod window;
use std::{mem::zeroed, ptr::null_mut as nil};
use windows_sys::{
    core::GUID,
    Win32::{
        Foundation::*,
        System::{LibraryLoader::*, Power::*},
        UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
const CPU: GUID = GUID::from_u128(0x5453325182be482496c147b60b740d00);
const KEYS: [GUID; 3] = [
    GUID::from_u128(0x75b0ae3fbce045a78c89c9611c25e100),
    GUID::from_u128(0x75b0ae3fbce045a78c89c9611c25e101),
    GUID::from_u128(0xbe3372380d824146a9604f3749d470c7),
];
fn label_for(i: usize) -> String {
    if i >= 3 {
        return crate::lang::pick("Свои настройки", "Custom settings").into();
    }
    let (m, t) = presets()[i];
    format!("{}  ·  {}  ·  {}", titles()[i], cap(m), boost()[t as usize])
}
use modes::*;
mod modes;
fn check(e: u32) -> Result<(), String> {
    if e == 0 {
        Ok(())
    } else {
        Err(std::io::Error::from_raw_os_error(e as i32).to_string())
    }
}
unsafe fn read(g: &GUID) -> Result<Values, String> {
    let mut v = [0; 3];
    for i in 0..3 {
        let code = PowerReadACValueIndex(nil(), g, &CPU, &KEYS[i], &mut v[i]);
        if i == 1 && matches!(code, 2 | 50 | 1168) {
            v[i] = v[0];
        } else {
            check(code)?
        }
    }
    Ok(v)
}
unsafe fn write(g: &GUID, v: Values) -> Result<(), String> {
    for i in 0..3 {
        if i == 1 {
            let mut n = 0;
            if matches!(
                PowerReadACValueIndex(nil(), g, &CPU, &KEYS[i], &mut n),
                2 | 50 | 1168
            ) {
                continue;
            }
        }
        check(PowerWriteACValueIndex(nil(), g, &CPU, &KEYS[i], v[i]))?
    }
    check(PowerSetActiveScheme(nil(), g))?;
    if read(g)? != v {
        return Err(crate::lang::pick(
            "Windows не сохранила значения",
            "Windows could not save these values",
        )
        .into());
    }
    Ok(())
}
use battery::power;
fn w(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}
// Older Windows versions already have square corners and ignore this attribute.
unsafe fn square_corners(h: HWND) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    };
    let preference = DWMWCP_DONOTROUND;
    DwmSetWindowAttribute(
        h,
        DWMWA_WINDOW_CORNER_PREFERENCE as u32,
        (&preference as *const i32).cast(),
        std::mem::size_of_val(&preference) as u32,
    );
}

// MessageBoxIndirectW owns its window. Style the dialog when this UI thread activates it.
unsafe extern "system" fn dialog_style(code: i32, a: usize, b: isize) -> isize {
    if code == HCBT_ACTIVATE as i32 && GetClassLongPtrW(a as HWND, GCW_ATOM) == 32770 {
        square_corners(a as HWND);
    }
    CallNextHookEx(nil(), code, a, b)
}

unsafe fn alert(t: &str) {
    let caption = w("QMode");
    let message = w(t);
    let mut params: MSGBOXPARAMSW = zeroed();
    params.cbSize = std::mem::size_of_val(&params) as u32;
    params.hInstance = GetModuleHandleW(nil());
    params.lpszCaption = caption.as_ptr();
    params.lpszText = message.as_ptr();
    params.lpszIcon = 1usize as _;
    params.dwStyle = MB_TOPMOST | MB_USERICON;
    let thread = windows_sys::Win32::System::Threading::GetCurrentThreadId();
    let hook = SetWindowsHookExW(WH_CBT, Some(dialog_style), nil(), thread);
    MessageBoxIndirectW(&params);
    if !hook.is_null() {
        UnhookWindowsHookEx(hook);
    }
}
fn fill(a: &mut [u16], s: &str) {
    for (x, c) in a.iter_mut().zip(s.encode_utf16()) {
        *x = c
    }
}
const TRAY: u32 = WM_APP + 1;
unsafe fn tray(h: HWND, op: u32, i: usize, msg: &str) {
    let mut d: NOTIFYICONDATAW = zeroed();
    d.cbSize = std::mem::size_of_val(&d) as _;
    d.hWnd = h;
    d.uID = 1;
    d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    d.uCallbackMessage = TRAY;
    d.hIcon = SendMessageW(h, WM_GETICON, ICON_SMALL as usize, 0) as HICON;
    let source = format!(
        "{} • {}",
        if battery::dc() {
            crate::lang::pick("Батарея", "Battery")
        } else {
            crate::lang::pick("Сеть", "AC power")
        },
        if i == 4 {
            crate::lang::pick("Управляет Windows", "Managed by Windows").to_string()
        } else if i == 3 && battery::dc() {
            mirror_name()
        } else {
            label_for(i)
        }
    );
    fill(&mut d.szTip, &format!("QMode • {source}"));
    if !msg.is_empty() {
        d.uFlags |= NIF_INFO;
        fill(
            &mut d.szInfoTitle,
            crate::lang::pick("QMode · От сети", "QMode · Plugged in"),
        );
        fill(&mut d.szInfo, msg)
    }
    let ok = Shell_NotifyIconW(op, &d);

    if ok == 0 && op == NIM_ADD {
        alert(crate::lang::pick(
            "Не удалось создать значок в трее.",
            "Could not create the system tray icon.",
        ));
        PostQuitMessage(1)
    }
}
unsafe fn mirror_name() -> String {
    let i = battery::ac_index();
    local_format!(
        "Как от сети · {}",
        "Match AC · {}",
        titles()
            .get(i)
            .copied()
            .unwrap_or(crate::lang::pick("Параметры Windows", "Windows settings"))
    )
}
unsafe fn apply(h: HWND, n: usize) {
    match power(n) {
        Ok(i) => {
            tray(h, NIM_MODIFY, i, "");
            if i < 3 {
                overlay::show(i)
            } else if i == 3 && battery::dc() {
                overlay::show(9 + battery::ac_index())
            } else if i == 4 {
                overlay::show(13)
            }
        }
        Err(e) => alert(&e),
    }
}
unsafe fn menu(h: HWND) {
    let p = CreatePopupMenu();
    let i = power(4).unwrap_or(3);
    tray(h, NIM_MODIFY, i, "");
    let on = battery::dc();
    let locked = on && i == 4;
    let [(x, y), (u, v)] = display::get();
    for (n, t) in [
        &if locked {
            crate::lang::pick(
                "Батарея · Управляет Windows",
                "Battery · Managed by Windows",
            )
            .into()
        } else {
            format!(
                "{}\t{}",
                if on {
                    crate::lang::pick("Батарея", "Battery")
                } else {
                    crate::lang::pick("Питание от сети", "Plugged in")
                },
                settings::hint(0)
            )
        },
        &label_for(0),
        &label_for(1),
        &label_for(2),
        crate::lang::pick("Автозапуск при входе в Windows", "Start with Windows"),
        crate::lang::pick("Настройки…", "Settings…"),
        crate::lang::pick("Справка…", "Help…"),
        &format!("{x} × {y}  ↔  {u} × {v}\t{}", settings::hint(2)),
        &local_format!("Частота CPU\t{}", "CPU frequency\t{}", settings::hint(3)),
        &monitor::menu_text(),
        &local_format!(
            "От батареи   ·   {}",
            "On battery   ·   {}",
            battery::get()
                .choice
                .checked_sub(1)
                .map(|i| titles()
                    .get(i)
                    .copied()
                    .unwrap_or(crate::lang::pick("Как от сети", "Match AC")))
                .unwrap_or(crate::lang::pick("Управляет Windows", "Managed by Windows"))
        ),
        crate::lang::pick("Выход", "Exit"),
    ]
    .iter()
    .enumerate()
    {
        if n == 4 && on && !locked {
            AppendMenuW(
                p,
                if i == 3 { MF_CHECKED } else { 0 },
                12,
                w(&mirror_name()).as_ptr(),
            );
        }
        if n == 4 || n == 7 || n == 10 {
            AppendMenuW(p, MF_SEPARATOR, 0, nil());
        }
        AppendMenuW(
            p,
            if n == 0 || n == 9 || (locked && n <= 3) {
                MF_GRAYED
            } else if (n == 8 && monitor::enabled())
                || (n == 4 && overlay::enabled())
                || (n <= 3 && n == i + 1)
            {
                MF_CHECKED
            } else {
                0
            },
            n,
            w(t).as_ptr(),
        );
    }
    let mut point = zeroed();
    GetCursorPos(&mut point);
    SetForegroundWindow(h);
    let a = TrackPopupMenu(
        p,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        point.x,
        point.y,
        0,
        h,
        nil(),
    );
    DestroyMenu(p);
    PostMessageW(h, WM_NULL, 0, 0);
    match a {
        1..=3 => apply(h, a as usize - 1),
        4 => settings::toggle_startup(h, true),
        5 => settings::open(h),
        6 => settings::open_page(h, 2),
        7 => display::toggle(),
        8 => monitor::toggle(),
        10 => settings::open(h),
        12 => apply(h, 5),
        11 => {
            DestroyWindow(h);
        }
        _ => (),
    }
}
unsafe extern "system" fn proc(h: HWND, u: u32, a: usize, b: isize) -> isize {
    match u {
        TRAY => match b as u32 {
            WM_LBUTTONUP => apply(h, 3),
            WM_RBUTTONUP => menu(h),
            _ => (),
        },
        WM_POWERBROADCAST => {
            if a == 10 || a == 18 {
                battery::changed(h, true)
            }
            return 1;
        }
        WM_MEASUREITEM => {
            let m = &mut *(b as *mut windows_sys::Win32::UI::Controls::MEASUREITEMSTRUCT);
            m.itemHeight = 30;
            return 1;
        }
        WM_CTLCOLORLISTBOX => return ui::list_color(a as _),
        WM_PAINT if !GetDlgItem(h, 61).is_null() => ui::paint(h),
        WM_DRAWITEM => return ui::draw(b),
        WM_ERASEBKGND => return 1,
        WM_COMMAND => settings::command(h, a & 65535, a >> 16),
        WM_CLOSE => {
            ShowWindow(h, SW_HIDE);
        }
        WM_HOTKEY => match settings::action(a) {
            Some(0) => apply(h, 3),
            Some(1) => window::toggle(),
            Some(2) => display::toggle(),
            Some(3) => monitor::toggle(),
            _ => (),
        },
        WM_DISPLAYCHANGE => monitor::reposition(),
        WM_DESTROY => {
            if battery::dc() {
                if let Err(e) = battery::rearm() {
                    alert(&e)
                }
            }
            window::restore();
            tray(h, NIM_DELETE, 3, "");
            PostQuitMessage(0)
        }
        _ => return DefWindowProcW(h, u, a, b),
    }
    0
}
fn main() {
    unsafe {
        settings::load_language();
        let class = w("QMode.Power.Tray.1");
        if !FindWindowW(class.as_ptr(), nil()).is_null() {
            alert(
                crate::lang::pick("QMode уже запущен. Перед запуском другой версии выберите \"Выход\" в меню трея.", "QMode is already running. Choose \"Exit\" in the tray menu before starting another version."),
            );
            return;
        }
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(proc);
        wc.lpszClassName = class.as_ptr();
        wc.hInstance = GetModuleHandleW(nil());
        wc.hCursor = LoadCursorW(nil(), IDC_ARROW);
        wc.hbrBackground = 16usize as _;
        wc.hIcon = LoadIconW(wc.hInstance, 1usize as _);
        RegisterClassW(&wc);
        let style = WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN;
        let mut frame = RECT {
            left: 0,
            top: 0,
            right: 828,
            bottom: 568,
        };
        AdjustWindowRectEx(&mut frame, style, 0, 0);
        let h = CreateWindowExW(
            0,
            class.as_ptr(),
            w(crate::lang::pick(
                "QMode · Настройки",
                "QMode · Settings",
            ))
            .as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            frame.right - frame.left,
            frame.bottom - frame.top,
            nil(),
            nil(),
            wc.hInstance,
            nil(),
        );
        if h.is_null() {
            alert(crate::lang::pick(
                "Ошибка создания окна.",
                "Could not create the settings window.",
            ));
            return;
        }
        // LR_SHARED may return the already loaded large class icon.
        let small = LoadImageW(
            wc.hInstance,
            1usize as _,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            0,
        );
        let icon = if small.is_null() {
            wc.hIcon
        } else {
            small as HICON
        };
        SendMessageW(h, WM_SETICON, ICON_SMALL as usize, icon as isize);
        SendMessageW(h, WM_SETICON, ICON_BIG as usize, wc.hIcon as isize);
        square_corners(h);
        let dark = 1i32;
        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
            h,
            20,
            (&dark as *const i32).cast(),
            4,
        );
        settings::load_config();
        battery::changed(h, false);
        let i = match power(4) {
            Ok(i) => i,
            Err(e) => {
                alert(&e);
                return;
            }
        };
        tray(h, NIM_ADD, i, "");
        settings::init(h);
        // Notify Explorer about this executable only, including in-place upgrades.
        if let Ok(path) = std::env::current_exe() {
            use std::os::windows::ffi::OsStrExt;
            let file: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
            if file.len() <= 260 {
                SHChangeNotify(
                    SHCNE_UPDATEITEM as i32,
                    SHCNF_PATHW,
                    file.as_ptr().cast(),
                    nil(),
                );
            }
        }
        let task = RegisterWindowMessageW(w("TaskbarCreated").as_ptr());
        let mut msg = zeroed();
        while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
            if msg.message == task && task != 0 {
                tray(h, NIM_ADD, power(4).unwrap_or(3), "")
            }
            if IsWindowVisible(h) != 0 && msg.message != WM_HOTKEY && IsDialogMessageW(h, &msg) != 0
            {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if !small.is_null() {
            DestroyIcon(small as HICON);
        }
    }
}
