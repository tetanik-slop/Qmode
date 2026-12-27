pub type Pair = [(u32, u32); 4];
pub const DEFAULT: Pair = [(3, 81), (3, 121), (3, 122), (3, 77)];
pub fn mods() -> [&'static str; 8] {
    [
        crate::lang::pick("Без модификатора", "None"),
        "Alt",
        "Ctrl",
        "Ctrl + Alt",
        "Shift",
        "Alt + Shift",
        "Ctrl + Shift",
        "Ctrl + Alt + Shift",
    ]
}
pub fn keys() -> Vec<u32> {
    (65..=90)
        .chain(48..=57)
        .chain((112..=135).filter(|&key| key != 123))
        .chain([32, 45, 36, 35, 33, 34])
        .collect()
}
pub fn name(k: u32) -> String {
    match k {
        112..=135 => format!("F{}", k - 111),
        32 => crate::lang::pick("Пробел", "Space").into(),
        45 => "Insert".into(),
        36 => "Home".into(),
        35 => "End".into(),
        33 => "Page Up".into(),
        34 => "Page Down".into(),
        _ => char::from_u32(k).unwrap_or('?').to_string(),
    }
}
pub fn label((m, k): (u32, u32)) -> String {
    if m == 0 {
        name(k)
    } else {
        format!("{} + {}", mods()[m as usize], name(k))
    }
}
pub fn validate(p: Pair) -> Result<Pair, &'static str> {
    if (0..4).any(|i| p[..i].contains(&p[i])) {
        return Err(crate::lang::pick(
            "Выберите разные сочетания для всех команд.",
            "Use a different shortcut for each action.",
        ));
    }
    for (m, k) in p {
        if m > 7 || !keys().contains(&k) {
            return Err(crate::lang::pick(
                "Выберите клавишу и модификатор.",
                "Choose a key and a modifier.",
            ));
        }
        if m & 3 == 0 && k < 112 {
            return Err(crate::lang::pick("Для этой клавиши добавьте Ctrl или Alt. Отдельно можно использовать функциональные клавиши.", "Add Ctrl or Alt to this key. Function keys can be used on their own."));
        }
    }
    Ok(p)
}
pub fn parse(s: &str) -> Option<Pair> {
    let v = s
        .split_whitespace()
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let mut p = DEFAULT;
    match v[..] {
        [a, b, c, d] => {
            p[0] = (a, b);
            p[1] = (c, d);
            for i in 2..4 {
                if p[..i].contains(&p[i]) {
                    p[i] = (3, (65..=90).find(|&k| !p[..i].contains(&(3, k)))?);
                }
            }
        }
        [a, b, c, d, e, f, g, h, ..] => p = [(a, b), (c, d), (e, f), (g, h)],
        _ => return None,
    }
    // Migrate only the old resolution binding, never another action.
    if p[2] == (3, 123) || (v.len() <= 12 && p[2] == (3, 82)) {
        p[2] = [122, 120, 119, 118]
            .into_iter()
            .map(|k| (3, k))
            .find(|key| !p.contains(key))?;
    }
    validate(p).ok()
}
#[test]
fn migration() {
    assert_eq!(parse("3 81 3 121"), Some(DEFAULT));
    assert!(parse("3 82 3 77").is_some());
    assert!(parse("3 81 3 121 3 77 3 77").is_none());
    assert_eq!(
        parse("3 81 3 121 3 82 3 77 1920 1200 2560 1600"),
        Some(DEFAULT)
    );
}
#[test]
fn screen_key() {
    assert_eq!(label(DEFAULT[2]), "Ctrl + Alt + F11");
    assert_eq!(
        parse("3 81 3 121 3 82 3 77 1920 1200 2560 1600 2800").unwrap()[2],
        (3, 82)
    );
    assert!(parse("3 123 3 121 3 82 3 77").is_none());
}

#[test]
fn migrate_screen_shortcut() {
    assert!(!keys().contains(&123));
    assert_eq!(
        parse("3 81 3 121 3 123 3 77 1920 1200 2560 1600 3000"),
        Some(DEFAULT)
    );
    let p = parse("3 122 3 120 3 123 3 77").unwrap();
    assert_eq!(p, [(3, 122), (3, 120), (3, 119), (3, 77)]);
    assert_eq!(parse("3 81 3 121 3 116 3 77").unwrap()[2], (3, 116));
    assert!(parse("3 81 3 121 3 122 3 122").is_none());
}
