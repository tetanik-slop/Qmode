use super::*;
use keys::*;
use std::cell::Cell;

thread_local! {
static CABLE:Cell<bool>=const{Cell::new(true)};
static PAIR:Cell<Pair>=const{Cell::new(DEFAULT)};
static IDS:Cell<[i32;4]>=const{Cell::new([0;4])};
}
fn path() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("QModePublic.conf")
}
pub fn action(a: usize) -> Option<usize> {
    IDS.get().iter().position(|&id| id != 0 && id as usize == a)
}
pub fn hint(i: usize) -> String {
    format!(
        "{}{}",
        label(PAIR.get()[i]),
        if IDS.get()[i] == 0 {
            crate::lang::pick(" (занято)", " (in use)")
        } else {
            ""
        }
    )
}
unsafe fn register(h: HWND, id: i32, (m, k): (u32, u32)) -> bool {
    RegisterHotKey(h, id, m | MOD_NOREPEAT, k) != 0
}
pub fn cable() -> bool {
    CABLE.get()
}
pub fn load_config() {
    if let Ok(s) = std::fs::read_to_string(path()) {
        display::load(&s);
        PAIR.set(parse(&s).unwrap_or(DEFAULT));
        battery::set(battery::Plan::load(&s));
        CABLE.set(battery::cable_enabled(&s));
        if let Some(p) = decode(&s) {
            set(p)
        }
    }
}
pub unsafe fn init(h: HWND) {
    let p = PAIR.get();
    let mut ids = [0; 4];
    for i in 0..4 {
        let id = i as i32 + 1;
        if register(h, id, p[i]) {
            ids[i] = id
        } else {
            alert(&local_format!(
                "{} недоступно. Откройте \"Настройки\" в меню QMode.",
                "{} is unavailable. Open Settings from the QMode tray menu.",
                label(p[i])
            ))
        }
    }
    IDS.set(ids)
}
unsafe fn save(h: HWND, p: Pair, res: display::Modes, profiles: Presets) -> Result<(), String> {
    let p = validate(p)?;
    let old = IDS.get();
    let mut next = [0; 4];
    // Reserve new combinations before releasing any active shortcuts.
    let result = (|| {
        for i in 0..4 {
            if let Some(j) = PAIR.get().iter().position(|k| *k == p[i]) {
                if old[j] != 0 || p == PAIR.get() {
                    next[i] = old[j];
                    continue;
                }
            }
            let id = (1..=8)
                .find(|id| !old.contains(id) && !next.contains(id))
                .unwrap();
            if !register(h, id, p[i]) {
                return Err(local_format!(
                    "{} занято или зарезервировано. Выберите другое сочетание.",
                    "{} is in use or reserved. Choose another shortcut.",
                    label(p[i])
                ));
            }
            next[i] = id;
        }
        let [(a, b), (c, d), (e, f), (g, j)] = p;
        let mhz = profiles
            .iter()
            .map(|(f, b)| format!("{f} {b}"))
            .collect::<Vec<_>>()
            .join(" ");
        let tmp = path().with_extension("public.tmp");
        let n = if auto() {
            1 + SendMessageW(GetDlgItem(h, 56), CB_GETCURSEL, 0, 0)
        } else {
            0
        };
        if !(0..=4).contains(&n) {
            return Err(
                crate::lang::pick("Выберите режим батареи.", "Choose a battery profile.").into(),
            );
        }
        battery::save(n as usize, profiles, |plan| {
            let bat = plan.encode();
            std::fs::write(
                &tmp,
                format!(
                    "{a} {b} {c} {d} {e} {f} {g} {j} {} {} {} {} {mhz} {bat} {}",
                    res[0].0,
                    res[0].1,
                    res[1].0,
                    res[1].1,
                    cable() as u8
                ),
            )
            .and_then(|_| std::fs::rename(tmp, path()))
            .map_err(|e| local_format!("Ошибка сохранения: {e}", "Could not save settings: {e}"))
        })
    })();
    let (drop_ids, keep) = if result.is_ok() {
        display::set(res);
        PAIR.set(p);
        IDS.set(next);
        (old, next)
    } else {
        (next, old)
    };
    for id in drop_ids {
        if id != 0 && !keep.contains(&id) {
            UnregisterHotKey(h, id);
        }
    }
    result
}
unsafe fn child(
    h: HWND,
    id: i32,
    class: &str,
    t: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    style: u32,
) -> HWND {
    let c = CreateWindowExW(
        0,
        w(class).as_ptr(),
        w(t).as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        width,
        height,
        h,
        id as _,
        GetModuleHandleW(nil()),
        nil(),
    );
    SendMessageW(c, WM_SETFONT, ui::font() as usize, 1);
    c
}
unsafe fn combo(h: HWND, id: i32, x: i32, y: i32, width: i32, items: Vec<String>) {
    let c = child(
        h,
        id,
        "COMBOBOX",
        "",
        x,
        y,
        width,
        320,
        (CBS_DROPDOWNLIST | CBS_OWNERDRAWFIXED | CBS_HASSTRINGS) as u32 | WS_VSCROLL | WS_TABSTOP,
    );
    SendMessageW(
        c,
        CB_SETITEMHEIGHT,
        usize::MAX,
        if id == 72 { 30 } else { 28 },
    );
    SendMessageW(c, CB_SETITEMHEIGHT, 0, 30);
    use windows_sys::Win32::UI::Controls::{GetComboBoxInfo, COMBOBOXINFO};
    let mut info: COMBOBOXINFO = zeroed();
    info.cbSize = std::mem::size_of_val(&info) as u32;
    if GetComboBoxInfo(c, &mut info) != 0 && !info.hwndList.is_null() {
        square_corners(info.hwndList);
    }
    SetWindowSubclass(c, Some(ui::combo_proc), 1, 0);
    for item in items {
        SendMessageW(c, CB_ADDSTRING, 0, w(&item).as_ptr() as isize);
    }
}
pub const KEY_COLUMNS: [i32; 2] = [320, 570];
const FIELD_WIDTH: i32 = 214;
pub const fn key_row(index: i32) -> i32 {
    152 + 52 * index
}

fn buttons() -> [(i32, &'static str, i32, i32, i32); 9] {
    [
        (73, "GitHub", 720, 16, 36),
        (74, lang::pick("Сообщить об ошибке", "Report a bug"), 764, 16, 36),
        (61, crate::lang::pick("Профили", "Profiles"), 28, 72, 252),
        (
            62,
            crate::lang::pick("Клавиши и экран", "Shortcuts and display"),
            288,
            72,
            252,
        ),
        (63, crate::lang::pick("Справка", "Help"), 548, 72, 252),
        (
            57,
            crate::lang::pick("Управлять питанием от батареи", "Manage power on battery"),
            28,
            388,
            480,
        ),
        (
            58,
            crate::lang::pick(
                "Уведомления при подключении и отключении кабеля",
                "Notify me when I plug in or unplug the charger",
            ),
            28,
            464,
            480,
        ),
        (
            59,
            crate::lang::pick("Автозапуск при входе в Windows", "Start with Windows"),
            28,
            508,
            480,
        ),
        (
            31,
            crate::lang::pick("По умолчанию", "Restore defaults"),
            520,
            508,
            280,
        ),
    ]
}

fn items(id: i32) -> Vec<String> {
    match id {
        20 | 22 | 24 | 26 => mods().map(String::from).to_vec(),
        21 | 23 | 25 | 27 => keys().into_iter().map(name).collect(),
        50 | 52 | 54 => options().into_iter().map(cap).collect(),
        51 | 53 | 55 => boost().map(String::from).to_vec(),
        56 => titles()
            .into_iter()
            .chain([lang::pick("Как от сети", "Match AC")])
            .map(String::from)
            .collect(),
        72 => lang::options().into_iter().map(String::from).collect(),
        71 => help::topics().map(String::from).to_vec(),
        _ => unreachable!(),
    }
}

unsafe fn build(h: HWND) {
    for i in 0..3 {
        let id = 50 + 2 * i;
        combo(h, id, 244, 169 + 76 * i, 140, items(id));
        combo(h, id + 1, 396, 169 + 76 * i, 388, items(id + 1));
    }
    for i in 0..4 {
        for (col, x) in KEY_COLUMNS.into_iter().enumerate() {
            let id = 20 + 2 * i + col as i32;
            combo(h, id, x, key_row(i) + 5, FIELD_WIDTH, items(id));
        }
    }
    for i in 0..2 {
        combo(
            h,
            41 + i,
            KEY_COLUMNS[i as usize],
            key_row(4) + 5,
            FIELD_WIDTH,
            vec![],
        );
    }
    combo(h, 56, 520, 390, 280, items(56));
    combo(h, 71, 28, 122, 772, items(71));
    SendMessageW(GetDlgItem(h, 71), CB_SETCURSEL, 0, 0);
    for (id, t, x, y, width) in buttons() {
        if id == 31 {
            combo(h, 72, x, y - 44, width, items(72));
            SendMessageW(GetDlgItem(h, 72), CB_SETCURSEL, lang::choice(), 0);
        }
        let button = child(
            h,
            id,
            "BUTTON",
            t,
            x,
            y,
            width,
            36,
            WS_TABSTOP | BS_OWNERDRAW as u32,
        );
        if matches!(id, 73 | 74) {
            SetWindowSubclass(button, Some(ui::link_proc), 1, 0);
        }
    }
    ui::page(h, 0)
}
unsafe fn fill_profiles(h: HWND, p: Presets) {
    for (i, (m, t)) in p.into_iter().enumerate() {
        let id = 50 + 2 * i as i32;
        SendMessageW(
            GetDlgItem(h, id),
            CB_SETCURSEL,
            options().iter().position(|v| *v == m).unwrap(),
            0,
        );
        SendMessageW(GetDlgItem(h, id + 1), CB_SETCURSEL, t as usize, 0);
    }
}
unsafe fn fill(h: HWND, p: Pair) {
    for i in 0..4 {
        let (m, k) = p[i];
        for (j, a) in [m as usize, keys().iter().position(|v| *v == k).unwrap()]
            .iter()
            .enumerate()
        {
            SendMessageW(GetDlgItem(h, 20 + (2 * i + j) as i32), CB_SETCURSEL, *a, 0);
        }
    }
}
unsafe fn list(h: HWND, r: display::Modes) {
    let all = display::available();
    for i in 0..2 {
        let c = GetDlgItem(h, 41 + i);
        SendMessageW(c, CB_RESETCONTENT, 0, 0);
        for &(x, y) in &all {
            let n = SendMessageW(
                c,
                CB_ADDSTRING,
                0,
                w(&format!("{x} × {y}")).as_ptr() as isize,
            );
            SendMessageW(
                c,
                CB_SETITEMDATA,
                n as usize,
                ((x as isize) << 16) | y as isize,
            );
            if (x, y) == r[i as usize] {
                SendMessageW(c, CB_SETCURSEL, n as usize, 0);
            }
        }
    }
}
pub unsafe fn open(h: HWND) {
    open_page(h, 0)
}
pub unsafe fn open_page(h: HWND, page: usize) {
    if GetDlgItem(h, 61).is_null() {
        build(h);
    }
    if IsWindowVisible(h) == 0 {
        refresh(h)
    }
    refresh_startup(h);
    ui::page(h, page);
    ShowWindow(h, SW_SHOWNORMAL);
    SetForegroundWindow(h);
    SetFocus(GetDlgItem(h, 61 + page as i32));
}
unsafe fn refresh(h: HWND) {
    list(h, display::get());
    fill(h, PAIR.get());
    fill_profiles(h, presets());
    let n = battery::get().choice;
    SendMessageW(GetDlgItem(h, 56), CB_SETCURSEL, n.saturating_sub(1), 0);
    check_auto(h, n != 0);
    windows_sys::Win32::Graphics::Gdi::InvalidateRect(GetDlgItem(h, 58), nil(), 0);
}
const PROJECT: &str = "https://github.com/tetanik-slop/Qmode";
const BUG_REPORT: &str = "https://github.com/tetanik-slop/Qmode/issues/new?template=bug.md";

unsafe fn open_project_link(h: HWND, id: usize) {
    let url = w(if id == 73 { PROJECT } else { BUG_REPORT });
    let result = ShellExecuteW(h, w("open").as_ptr(), url.as_ptr(), nil(), nil(), SW_SHOWNORMAL);
    if result as isize <= 32 {
        alert(lang::pick("Не удалось открыть браузер.", "Could not open your browser."));
    }
}

#[test]
fn header_buttons_fit_and_link_to_the_project() {
    for index in [1, 2] {
        lang::select(index, 0);
        let all = buttons();
        let links: Vec<_> = all.iter().filter(|b| matches!(b.0, 73 | 74)).collect();
        assert_eq!(links.len(), 2);
        assert!(links.iter().all(|b| b.3 + 36 < 72 && b.4 == 36));
        assert!(links[0].2 + links[0].4 + 8 <= links[1].2);
        assert_eq!(links[1].2 + links[1].4, 800);
        assert_eq!(links[1].1, if index == 1 { "Report a bug" } else { "Сообщить об ошибке" });
    }
    assert_eq!(BUG_REPORT, format!("{PROJECT}/issues/new?template=bug.md"));
}

pub unsafe fn command(h: HWND, id: usize, code: usize) {
    let old = cable();
    match id {
        57 if code == 0 => check_auto(h, !auto()),
        58 if code == 0 => {
            CABLE.set(!old);
            windows_sys::Win32::Graphics::Gdi::InvalidateRect(GetDlgItem(h, 58), nil(), 0);
        }
        59 if code == 0 => return toggle_startup(h, false),
        61..=63 if code == 0 => return ui::page(h, id - 61),
        73 | 74 if code == 0 => return open_project_link(h, id),
        72 => {
            let c = GetDlgItem(h, 72);
            if code == CBN_CLOSEUP as usize
                || (code == CBN_SELCHANGE as usize
                    && SendMessageW(c, CB_GETDROPPEDSTATE, 0, 0) == 0)
            {
                change_language(h, c);
            }
            return;
        }
        71 => {
            if matches!(code as u32, CBN_SELCHANGE | CBN_SELENDOK | CBN_CLOSEUP) {
                windows_sys::Win32::Graphics::Gdi::InvalidateRect(h, nil(), 0);
            }
            return;
        }
        31 if code == 0 => {
            CABLE.set(true);
            windows_sys::Win32::Graphics::Gdi::InvalidateRect(GetDlgItem(h, 58), nil(), 0);
            check_auto(h, false);
            fill(h, DEFAULT);
            fill_profiles(h, BASE);
            SendMessageW(GetDlgItem(h, 56), CB_SETCURSEL, 0, 0);
            list(h, display::DEFAULTS);
            ui::page(h, 0)
        }
        20..=27 | 41 | 42 | 50..=56 => {
            if code != CBN_SELENDOK as usize
                && !(code == CBN_SELCHANGE as usize
                    && SendMessageW(GetDlgItem(h, id as i32), CB_GETDROPPEDSTATE, 0, 0) == 0)
            {
                return;
            }
        }
        _ => return,
    }
    if let Err(e) = commit_fields(h, id) {
        CABLE.set(old);
        refresh(h);
        alert(&e)
    }
}
unsafe fn commit_fields(h: HWND, id: usize) -> Result<(), String> {
    let mut p = DEFAULT;
    for i in 0..4 {
        let index = |j: i32| {
            SendMessageW(GetDlgItem(h, 20 + 2 * i as i32 + j), CB_GETCURSEL, 0, 0) as usize
        };
        p[i] = (index(0) as u32, keys().get(index(1)).copied().unwrap_or(0));
    }
    let mut res = if id == 31 {
        display::DEFAULTS
    } else {
        display::get()
    };
    for i in 0..2 {
        let c = GetDlgItem(h, 41 + i);
        let n = SendMessageW(c, CB_GETCURSEL, 0, 0);
        if n >= 0 {
            let v = SendMessageW(c, CB_GETITEMDATA, n as usize, 0) as u32;
            res[i as usize] = (v >> 16, v & 65535)
        }
    }
    if res[0] == res[1] {
        return Err(crate::lang::pick(
            "Выберите два разных разрешения.",
            "Choose two different resolutions.",
        )
        .into());
    }
    let mut profiles = BASE;
    for i in 0..3 {
        let sel = |id| SendMessageW(GetDlgItem(h, id), CB_GETCURSEL, 0, 0) as usize;
        let id = 50 + 2 * i as i32;
        let Some(&m) = options().get(sel(id)) else {
            return Err(crate::lang::pick("Выберите частоту", "Choose a frequency limit.").into());
        };
        let t = sel(id + 1);
        if t >= 7 {
            return Err(crate::lang::pick(
                "Выберите настройку турборежима",
                "Choose a Turbo Boost mode.",
            )
            .into());
        }
        profiles[i] = (m, t as u32);
    }

    save(h, p, res, profiles)?;
    set(profiles);
    tray(h, NIM_MODIFY, power(4).unwrap_or(3), "");
    Ok(())
}
thread_local! {static AUTO:Cell<bool>=const{Cell::new(false)};}
pub fn auto() -> bool {
    AUTO.get()
}
unsafe fn check_auto(h: HWND, on: bool) {
    AUTO.set(on);
    let c = GetDlgItem(h, 56);
    EnableWindow(c, on as i32);
    windows_sys::Win32::Graphics::Gdi::InvalidateRect(c, nil(), 0);
    windows_sys::Win32::Graphics::Gdi::InvalidateRect(GetDlgItem(h, 57), nil(), 0);
}

thread_local! { static STARTUP: Cell<bool> = const { Cell::new(false) }; }
pub fn startup_enabled() -> bool {
    STARTUP.get()
}
unsafe fn refresh_startup(h: HWND) {
    STARTUP.set(overlay::enabled());
    let button = GetDlgItem(h, 59);
    if !button.is_null() {
        windows_sys::Win32::Graphics::Gdi::InvalidateRect(button, nil(), 0);
    }
}
pub unsafe fn toggle_startup(h: HWND, notify: bool) {
    let result = overlay::toggle();
    refresh_startup(h);
    match result {
        Err(e) => alert(&e),
        Ok(true) if notify => alert(crate::lang::pick(
            "Автозапуск при входе в Windows включён.",
            "QMode will start when you sign in to Windows.",
        )),
        Ok(false) if notify => alert(crate::lang::pick(
            "Автозапуск отключён.",
            "QMode will no longer start automatically.",
        )),
        _ => (),
    }
}

pub unsafe fn load_language() {
    let code = std::fs::read_to_string(path().with_extension("lang")).unwrap_or_default();
    lang::select(
        lang::decode(&code),
        windows_sys::Win32::Globalization::GetUserDefaultUILanguage(),
    );
}

unsafe fn change_language(h: HWND, c: HWND) {
    let next = SendMessageW(c, CB_GETCURSEL, 0, 0) as usize;
    if next >= lang::options().len() || next == lang::choice() {
        return;
    }
    if let Err(e) = lang::save(&path().with_extension("lang"), next) {
        SendMessageW(c, CB_SETCURSEL, lang::choice(), 0);
        alert(&local_format!(
            "Не удалось сохранить язык: {e}",
            "Could not save language: {e}"
        ));
        return;
    }
    lang::select(
        next,
        windows_sys::Win32::Globalization::GetUserDefaultUILanguage(),
    );
    SetWindowTextW(
        h,
        w(lang::pick(
            "QMode · Настройки",
            "QMode · Settings",
        ))
        .as_ptr(),
    );
    for (id, caption, ..) in buttons() {
        let button = GetDlgItem(h, id);
        SetWindowTextW(button, w(caption).as_ptr());
        windows_sys::Win32::Graphics::Gdi::InvalidateRect(button, nil(), 0);
    }
    for id in (20..28).chain(50..57).chain([71, 72]) {
        let field = GetDlgItem(h, id);
        let selected = SendMessageW(field, CB_GETCURSEL, 0, 0);
        SendMessageW(field, CB_RESETCONTENT, 0, 0);
        for item in items(id) {
            SendMessageW(field, CB_ADDSTRING, 0, w(&item).as_ptr() as isize);
        }
        SendMessageW(field, CB_SETCURSEL, selected as usize, 0);
    }
    windows_sys::Win32::Graphics::Gdi::InvalidateRect(h, nil(), 0);
    tray(h, NIM_MODIFY, power(4).unwrap_or(3), "");
    SetFocus(c);
}
