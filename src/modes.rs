pub type Values = [u32; 3];
pub type Presets = [(u32, u32); 3];
pub const KEEP: u32 = u32::MAX;
pub const BASE: Presets = [(KEEP, 0), (3000, 1), (0, 2)];
pub fn boost() -> [&'static str; 7] {
    [
        crate::lang::pick("Отключён", "Disabled"),
        crate::lang::pick("Включён", "Enabled"),
        crate::lang::pick("Агрессивный", "Aggressive"),
        crate::lang::pick("Эффективно включённый", "Efficient enabled"),
        crate::lang::pick("Эффективно агрессивный", "Efficient aggressive"),
        crate::lang::pick(
            "Агрессивный при гарантированном",
            "Aggressive at guaranteed performance",
        ),
        crate::lang::pick(
            "Эффективно агрессивный при гарантированном",
            "Efficient aggressive at guaranteed performance",
        ),
    ]
}
thread_local! {
static PROFILES:std::cell::Cell<Presets>=const{std::cell::Cell::new(BASE)};
static LAST:std::cell::Cell<usize>=const{std::cell::Cell::new(3)};
}
pub fn presets() -> Presets {
    PROFILES.get()
}
pub fn select(i: usize) {
    LAST.set(i)
}
pub fn set(p: Presets) {
    PROFILES.set(p)
}
pub fn options() -> Vec<u32> {
    [KEEP, 0]
        .into_iter()
        .chain((1000..=6000).step_by(100))
        .collect()
}
pub fn cap(m: u32) -> String {
    match m {
        KEEP => crate::lang::pick("Стандартное", "Default").into(),
        0 => crate::lang::pick("Без лимита", "No limit").into(),
        _ => local_format!("{},{} ГГц", "{}.{} GHz", m / 1000, m % 1000 / 100),
    }
}
pub fn decode(s: &str) -> Option<Presets> {
    let v = s
        .split_whitespace()
        .skip(12)
        .take(6)
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if let [a, b, c, d, e, f] = v[..] {
        let p = [(a, b), (c, d), (e, f)];
        if p.iter().all(|&(m, t)| options().contains(&m) && t <= 6) {
            return Some(p);
        }
    }
    None
}
#[cfg(test)]
pub fn profile(v: Values) -> usize {
    identify(presets(), v, v, LAST.get())
}
pub fn identify(p: Presets, v: Values, base: Values, last: usize) -> usize {
    let matches = |i: usize| resolve(p, base, i) == v;
    if last < 3 && matches(last) {
        return last;
    }
    (0..3)
        .filter(|&i| matches(i))
        .min_by_key(|&i| p[i].0 == KEEP)
        .unwrap_or(3)
}
#[cfg(test)]
pub fn target(v: Values, i: usize) -> Values {
    resolve(presets(), v, i)
}
pub fn resolve(p: Presets, v: Values, i: usize) -> Values {
    let (m, t) = p[i];
    if m == KEEP {
        [v[0], v[1], t]
    } else {
        [m, m, t]
    }
}
pub fn detail(i: usize) -> String {
    let (m, t) = presets()[i];
    let b = ["OFF", "ON", "MAX", "ECO ON", "ECO MAX", "AGG G", "ECO G"][t as usize];
    let f = match m {
        KEEP => " • DEFAULT".into(),
        0 => " • NO LIMIT".into(),
        _ => format!(" • {}.{} GHZ", m / 1000, m % 1000 / 100),
    };
    format!("TURBO {b}{f}")
}
#[test]
fn limits() {
    for i in 0..3 {
        for m in options() {
            for t in 0..7 {
                let mut p = BASE;
                p[i] = (m, t);
                set(p);
                select(i);
                let v = target([2300, 2100, 1], i);
                assert_eq!(profile(v), i);
                assert_eq!(v[2], t);
                assert_eq!(v[0], if m == KEEP { 2300 } else { m });
                assert_eq!(v[1], if m == KEEP { 2100 } else { m });
                assert!(detail(i).chars().count() * 12 + 78 < W);
                assert!(detail(i).chars().all(|c| c == ' ' || glyph(c) != [0; 7]));
                panel(i);
            }
        }
    }
    set(BASE);
    select(3)
}
#[test]
fn config() {
    let s = "0 ".repeat(12);
    assert_eq!(decode(&(s.clone() + "4294967295 0 3000 1 0 2")), Some(BASE));
    assert!(decode(&(s + "0 7 0 1 3000 2")).is_none());
}
#[test]
fn same() {
    set([(0, 2); 3]);
    for i in 0..3 {
        select(i);
        assert_eq!(profile([0, 0, 2]), i)
    }
    set(BASE);
    select(3)
}
#[test]
fn modes() {
    for start in [[0, 0, 2], [3000, 3000, 1], [2000, 3100, 4]] {
        let q = target(start, 0);
        assert_eq!(q, [start[0], start[1], 0]);
        assert_eq!(profile(q), 0);
        let b = target(q, 1);
        assert_eq!(b, [3000, 3000, 1]);
        assert_eq!(profile(b), 1);
        let a = target(b, 2);
        assert_eq!(a, [0, 0, 2]);
        assert_eq!(profile(a), 2);
    }
}
const FADE_IN: u64 = 140;
const FADE_OUT: u64 = 240;
const END: u64 = 1800;
const FADING: u64 = END - FADE_OUT;

pub fn opacity(ms: u64) -> u8 {
    (240 * ms.min(FADE_IN) / FADE_IN).min(240 * END.saturating_sub(ms) / FADE_OUT) as u8
}

// Skip the plateau where opacity is constant.
pub fn next_frame(ms: u64) -> Option<u32> {
    match ms {
        END.. => None,
        FADE_IN..FADING => Some((FADING - ms) as u32),
        _ => Some(20),
    }
}

#[test]
fn popup_schedule() {
    let mut time = 0;
    let mut updates = 0;
    while let Some(delay) = next_frame(time) {
        assert!(delay > 0);
        if delay > 20 {
            assert!((time..time + delay as u64).all(|t| opacity(t) == 240));
        }
        time += delay as u64;
        updates += 1;
    }
    assert_eq!((time, updates), (1800, 20));
    assert_eq!(next_frame(1900), None);
}

#[test]
fn fade() {
    assert_eq!(opacity(0), 0);
    assert_eq!(opacity(1000), 240);
    assert_eq!(opacity(1680), 120);
    assert_eq!(opacity(1800), 0);
}
pub fn position(left: i32, right: i32, bottom: i32) -> (i32, i32) {
    (left + (right - left - 388) / 2, bottom - 104)
}
#[test]
fn layout() {
    assert_eq!(position(0, 1920, 1040), (766, 936));
    assert_eq!(position(-1920, 0, 1080), (-1154, 976));
}
pub fn titles() -> [&'static str; 3] {
    [
        crate::lang::pick("Тихий", "Quiet"),
        crate::lang::pick("Сбалансированный", "Balanced"),
        crate::lang::pick("Агрессивный", "Aggressive"),
    ]
}
#[cfg(test)]
pub const DETAILS: [&str; 3] = ["TURBO OFF", "MAX 3 GHZ", "TURBO MAX"];
pub fn glyph(c: char) -> [u8; 7] {
    match c {
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'u' => [0, 0, 17, 17, 17, 19, 13],
        'i' => [4, 0, 12, 4, 4, 4, 14],
        'e' => [0, 0, 14, 17, 31, 16, 14],
        't' => [8, 8, 30, 8, 8, 9, 6],
        'a' => [0, 0, 14, 1, 15, 17, 15],
        'l' => [12, 4, 4, 4, 4, 4, 14],
        'n' => [0, 0, 22, 25, 17, 17, 17],
        'c' => [0, 0, 14, 17, 16, 17, 14],
        'd' => [1, 1, 15, 17, 17, 17, 15],
        'g' => [0, 0, 15, 17, 15, 1, 14],
        'r' => [0, 0, 22, 25, 16, 16, 16],
        's' => [0, 0, 15, 16, 14, 1, 30],
        'v' => [0, 0, 17, 17, 17, 10, 4],
        'У' => [17, 17, 17, 15, 1, 2, 28],
        'П' => [31, 17, 17, 17, 17, 17, 17],
        'Я' => [15, 17, 17, 15, 5, 9, 17],
        'М' => [17, 27, 21, 21, 17, 17, 17],
        '•' => [0, 0, 0, 12, 12, 0, 0],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 30, 1, 1, 17, 14],
        '6' => [6, 8, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 2, 12],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        'и' | 'й' => [0, 0, 17, 19, 21, 25, 17],
        'х' => [0, 0, 17, 10, 4, 10, 17],
        'б' => [3, 12, 16, 30, 17, 17, 14],
        'а' => [0, 0, 14, 1, 15, 17, 15],
        'л' => [0, 0, 15, 9, 9, 9, 17],
        'н' => [0, 0, 17, 17, 31, 17, 17],
        'с' => [0, 0, 15, 16, 16, 16, 15],
        'р' => [0, 0, 30, 17, 17, 17, 30],
        'о' => [0, 0, 14, 17, 17, 17, 14],
        'в' => [0, 0, 30, 17, 30, 17, 30],
        'ы' => [0, 0, 17, 17, 25, 21, 25],
        'г' => [0, 0, 31, 16, 16, 16, 16],
        'е' => [0, 0, 14, 17, 31, 16, 14],
        'А' | 'A' => [14, 17, 17, 31, 17, 17, 17],
        'Б' => [31, 16, 16, 30, 17, 17, 30],
        'В' => [30, 17, 17, 30, 17, 17, 30],
        'Г' => [31, 16, 16, 16, 16, 16, 16],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'К' => [17, 18, 20, 24, 20, 18, 17],
        'Е' => [31, 16, 16, 30, 16, 16, 31],
        'И' | 'Й' => [17, 17, 19, 21, 25, 17, 17],
        'Л' => [7, 9, 9, 9, 9, 9, 17],
        'Н' | 'H' => [17, 17, 17, 31, 17, 17, 17],
        'О' | 'O' => [14, 17, 17, 17, 17, 17, 14],
        'Р' => [30, 17, 17, 30, 16, 16, 16],
        'С' => [14, 17, 16, 16, 16, 17, 14],
        'Т' | 'T' => [31, 4, 4, 4, 4, 4, 4],
        'Х' | 'X' => [17, 17, 10, 4, 10, 17, 17],
        'Ы' => [17, 17, 17, 25, 21, 21, 25],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '.' => [0, 0, 0, 0, 0, 0, 4],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        _ => [0; 7],
    }
}
#[test]
fn lettering() {
    for s in titles().into_iter().chain(DETAILS) {
        assert!(76 + s.chars().count() * 18 < 374);
        for c in s.chars() {
            assert!(c == ' ' || glyph(c) != [0; 7], "{c}")
        }
    }
}
pub const W: usize = 388;
pub const H: usize = 72;
pub fn dot(mode: usize, x: i32, y: i32) -> Option<u32> {
    let r = x * x + y * y;
    match mode {
        0 => {
            let row = [
                ".....#.......",
                "...##........",
                "..##.........",
                ".##..........",
                ".##..........",
                "###..........",
                "####.........",
                "####........#",
                ".####......#.",
                ".######...##.",
                "..#########..",
                "...#######...",
                ".....###.....",
            ][(y + 6) as usize];
            (row.as_bytes()[(x + 6) as usize] == b'#').then_some(0xffffff)
        }
        1 if r <= 42 => {
            let upper = x * x + (y + 3).pow(2);
            let lower = x * x + (y - 3).pow(2);
            let white = if upper <= 1 {
                false
            } else if lower <= 1 {
                true
            } else if upper <= 9 {
                true
            } else if lower <= 9 {
                false
            } else {
                x < 0
            };
            Some(if white {
                0xffffff
            } else if r >= 31 {
                0xffffff
            } else {
                0x000000
            })
        }
        2 => {
            let row = [
                ".....#.......",
                ".....##......",
                ".....###.....",
                "....##.##....",
                "...##...#..#.",
                "..##....####.",
                ".##...#...##.",
                "##...###...##",
                "##..##.##..##",
                ".##.#...#.##.",
                ".####...####.",
                "..###...###..",
                "....#####....",
            ][(y + 6) as usize];
            (row.as_bytes()[(x + 6) as usize] == b'#').then_some(0xffffff)
        }
        _ => None,
    }
}
pub fn panel(i: usize) -> Vec<u32> {
    let mut p = vec![0x131313; W * H];
    const EDGE: u32 = 0x545454;
    p[..W].fill(EDGE);
    p[(H - 1) * W..].fill(EDGE);
    for row in p.chunks_exact_mut(W) {
        row[0] = EDGE;
        row[W - 1] = EDGE;
    }
    for y in -6..=6 {
        for x in -6..=6 {
            if let Some(c) = dot(i, x, y) {
                for dy in -1i32..=2 {
                    for dx in -1i32..=2 {
                        let d = dx.pow(2) + dy.pow(2);
                        if d <= 2 {
                            p[(35 + y * 4 + dy) as usize * W + (38 + x * 4 + dx) as usize] =
                                if d == 2 { (c & 0xfefefe) >> 1 } else { c };
                        }
                    }
                }
            }
        }
    }
    let text = detail(i);
    for (s, base, k, color) in [
        (titles()[i], 14usize, 3usize, 0xffffff),
        (text.as_str(), 47, 2, 0xbebebe),
    ] {
        for (n, c) in s.chars().enumerate() {
            let l = 78 + n * 6 * k;
            if c == 'р' {
                for y in base + 21..base + 27 {
                    p[y * W + l..y * W + l + 3].fill(color)
                }
            }
            if c == 'й' {
                for (dx, dy) in [(1, 0), (2, 1), (3, 0)] {
                    for y in 0..2 {
                        for x in 0..3 {
                            p[(base - 1 + dy * 2 + y) * W + l + 3 * dx + x] = color;
                        }
                    }
                }
            }
            for (row, bits) in glyph(c).iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        for y in 0..k {
                            let start = (base + row * k + y) * W + l + col * k;
                            p[start..start + k].fill(color);
                        }
                    }
                }
            }
        }
    }
    p
}
#[test]
fn panels() {
    assert_eq!(glyph('й'), glyph('и'));
    for i in 0..3 {
        let p = panel(i);
        assert_eq!(p.len(), W * H);
        assert!(p
            .chunks(W)
            .skip(1)
            .take(H - 2)
            .all(|r| r[370..W - 1].iter().all(|v| *v == 0x131313)));
    }
}
#[test]
fn monochrome() {
    for i in 0..3 {
        assert!(panel(i).iter().all(|v| v % 0x010101 == 0));
        assert!(titles()[i].chars().skip(1).all(char::is_lowercase));
    }
}
#[test]
fn silhouettes() {
    for y in -6..=6 {
        for x in -6..=6 {
            assert_eq!(dot(0, x, y), dot(0, -y, -x));
        }
    }
    for x in -6..=6 {
        assert!((-6..=6).any(|y| dot(2, x, y).is_some()));
    }
}
pub fn pixel_text(p: &mut [u32], width: usize, x: usize, y: usize, s: &str) {
    for (n, c) in s.chars().enumerate() {
        let l = x + n * 12;
        if l + 10 > width || y + 14 > p.len() / width {
            break;
        }
        for (row, bits) in glyph(c).iter().enumerate() {
            for col in 0..5 {
                if bits & (16 >> col) != 0 {
                    for dy in 0..2 {
                        let a = (y + row * 2 + dy) * width + l + 2 * col;
                        p[a..a + 2].fill(0xeeeeee);
                    }
                }
            }
        }
    }
}
#[test]
fn stats_text() {
    for c in "CPU0123456789.-GHZ".chars() {
        assert_ne!(glyph(c), [0; 7])
    }
    let mut p = panel(0);
    pixel_text(&mut p, W, 274, 47, "4.40 GHZ");
}
pub fn last() -> usize {
    LAST.get()
}
pub fn route(
    old: [Values; 2],
    base: [Values; 2],
    p: Presets,
    auto: usize,
    on: bool,
    i: usize,
) -> [Values; 2] {
    let mut next = old;
    if !on {
        next[0] = resolve(p, base[0], i)
    }
    if auto != 0 {
        let choice = if on { i } else { auto - 1 };
        next[1] = if choice == 3 {
            next[0]
        } else {
            resolve(p, base[1], choice)
        };
    }
    next
}
pub fn cycle(on: bool, choice: usize, idx: usize) -> Option<usize> {
    match (on, choice) {
        (true, 0) => None,
        (true, _) => Some((idx + 1) % 4),
        _ => Some(if idx >= 2 { 0 } else { idx + 1 }),
    }
}
#[test]
fn no_dc_writes() {
    let b = [[0, 0, 2], [1450, 1750, 4]];
    for i in 0..3 {
        assert_eq!(route(b, b, BASE, 0, false, i)[1], b[1]);
        assert_eq!(route(b, b, BASE, 0, true, i), b);
        assert_eq!(cycle(true, 0, i), None);
    }
}
#[test]
fn battery_cycle() {
    let b = [[3000, 3000, 1], [1900, 1500, 0]];
    let mut v = b;
    for i in 0..4 {
        let j = cycle(true, 1, i).unwrap();
        v = route(v, b, BASE, 1, true, j);
        assert_eq!(v[0], b[0]);
        if j == 3 {
            assert_eq!(v[1], b[0])
        }
    }
    assert_eq!(v, b);
    assert_eq!(cycle(false, 4, 2), Some(0));
}
#[test]
fn follow_ac() {
    let b = [[2700, 2600, 5], [2000, 1800, 0]];
    for i in 0..3 {
        let n = route(b, b, BASE, 4, false, i);
        assert_eq!(n[0], n[1]);
    }
    assert_eq!(route(b, b, BASE, 1, true, 3), [b[0]; 2]);
}
pub fn mirror_panel(idx: usize) -> Vec<u32> {
    let mut p = source_panel(idx.min(2), true);
    for r in p.chunks_mut(W).take(68).skip(44) {
        r[76..W - 1].fill(0x131313)
    }
    if idx < 3 {
        pixel_text(
            &mut p,
            W,
            78,
            47,
            crate::lang::pick("КАК ОТ СЕТИ", "MATCH AC"),
        )
    } else {
        for r in p.chunks_mut(W).take(44).skip(4) {
            r[76..W - 1].fill(0x131313)
        }
        pixel_text(
            &mut p,
            W,
            78,
            20,
            crate::lang::pick("КАК ОТ СЕТИ", "MATCH AC"),
        );
        pixel_text(&mut p, W, 78, 47, "WINDOWS")
    }
    p
}
#[test]
fn mirror_text() {
    for c in crate::lang::pick("КАКОТСЕТИWINDOWS", "MATCHACWINDOWS").chars() {
        assert_ne!(glyph(c), [0; 7])
    }
    for i in 0..4 {
        assert_eq!(mirror_panel(i).len(), W * H)
    }
}
pub fn source_panel(i: usize, dc: bool) -> Vec<u32> {
    let mut p = panel(i);
    for row in p.chunks_mut(W).take(69).skip(3) {
        row[3..72].fill(0x131313)
    }
    let rows = if dc {
        [
            0, 0, 0, 0, 0x7ffc, 0x4004, 0x5c07, 0x5c05, 0x5c05, 0x5c07, 0x4004, 0x7ffc, 0, 0, 0, 0,
        ]
    } else {
        [
            0, 0x660, 0x660, 0x660, 0x660, 0x1ff8, 0x1ff8, 0x1ff8, 0xff0, 0x7e0, 0x3c0, 0x180,
            0x180, 0x180, 0x180, 0,
        ]
    };
    for (y, row) in rows.iter().enumerate() {
        for x in 0..16 {
            if row & (0x8000 >> x) != 0 {
                for dy in 0..3 {
                    let n = (12 + 3 * y + dy) * W + 14 + 3 * x;
                    p[n..n + 3].fill(0xffffff)
                }
            }
        }
    }
    p
}
#[test]
fn source_icons() {
    assert_ne!(source_panel(0, true), source_panel(0, false));
}

pub fn windows_panel(dc: bool) -> Vec<u32> {
    let mut p = source_panel(0, dc);
    for row in p.chunks_mut(W).take(H - 1).skip(1) {
        row[74..W - 1].fill(0x131313)
    }
    pixel_text(
        &mut p,
        W,
        78,
        15,
        if dc {
            crate::lang::pick("ОТ БАТАРЕИ", "ON BATTERY")
        } else {
            crate::lang::pick("ОТ СЕТИ", "PLUGGED IN")
        },
    );
    pixel_text(
        &mut p,
        W,
        78,
        43,
        crate::lang::pick("УПРАВЛЯЕТ WINDOWS", "MANAGED BY WINDOWS"),
    );
    p
}
#[test]
fn windows_text() {
    for c in crate::lang::pick(
        "ОТБАТАРЕИСУПРАВЛЯЕТWINDOWS",
        "ONBATTERYPLUGGEDINMANAGEDBYWINDOWS",
    )
    .chars()
    {
        assert_ne!(glyph(c), [0; 7], "{c}")
    }
    assert_ne!(windows_panel(true), windows_panel(false));
}

#[test]
fn standard_and_unlimited_examples() {
    for turbo in 0..=6 {
        let p = [(KEEP, turbo), (0, turbo), BASE[2]];
        for original in [[0, 0, 2], [3000, 3000, 2], [3000, 0, 2]] {
            let standard = resolve(p, original, 0);
            let unlimited = resolve(p, original, 1);
            assert_eq!(standard, [original[0], original[1], turbo]);
            assert_eq!(unlimited, [0, 0, turbo]);
            assert_eq!(standard == unlimited, original[..2] == [0, 0]);
        }
    }
}

#[test]
fn solid_notification_edges() {
    fn check(p: Vec<u32>) {
        assert_eq!(p.len(), W * H);
        for (y, row) in p.chunks_exact(W).enumerate() {
            if y == 0 || y == H - 1 {
                assert!(row.iter().all(|&pixel| pixel == 0x545454));
            } else {
                assert_eq!([row[0], row[W - 1]], [0x545454; 2]);
            }
        }
        assert_eq!(p[W + 1], 0x131313);
    }
    for i in 0..3 {
        check(panel(i));
        check(source_panel(i, false));
        check(source_panel(i, true));
    }
    for i in 0..4 {
        check(mirror_panel(i));
    }
    check(windows_panel(false));
    check(windows_panel(true));
}

#[test]
fn bilingual_profiles_and_notifications() {
    for index in [1, 2] {
        crate::lang::select(index, 0);
        lettering();
        windows_text();
        mirror_text();
        solid_notification_edges();
        assert_eq!(cap(3000), if index == 1 { "3.0 GHz" } else { "3,0 ГГц" });
        assert_eq!(titles()[0], if index == 1 { "Quiet" } else { "Тихий" });
        assert_eq!(boost().len(), 7);
    }
}
