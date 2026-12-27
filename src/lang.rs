use std::cell::Cell;

pub fn options() -> [&'static str; 3] {
    [pick("Система", "System"), "English", "Русский"]
}
const CODES: [&str; 3] = ["auto", "en", "ru"];
thread_local! {
    static CHOICE: Cell<usize> = const { Cell::new(0) };
    static RU: Cell<bool> = const { Cell::new(false) };
}

pub fn decode(code: &str) -> usize {
    CODES.iter().position(|&s| s == code.trim()).unwrap_or(0)
}

pub fn choice() -> usize {
    CHOICE.get()
}
pub fn russian() -> bool {
    RU.get()
}

pub fn select(index: usize, ui_language: u16) {
    CHOICE.set(index);
    // Compare the primary language, independent of the region.
    RU.set(index == 2 || (index == 0 && ui_language & 0x03ff == 0x19));
}

pub fn save(path: &std::path::Path, index: usize) -> std::io::Result<()> {
    let tmp = path.with_extension("lang.tmp");
    std::fs::write(&tmp, CODES[index])?;
    std::fs::rename(tmp, path)
}

pub fn pick(ru: &'static str, en: &'static str) -> &'static str {
    if russian() {
        ru
    } else {
        en
    }
}

#[test]
fn language_selection() {
    for id in [0x0419, 0x0819, 0x0409, 0x0411, 0x0407, 0] {
        for (index, code) in CODES.iter().enumerate() {
            select(decode(code), id);
            assert_eq!(choice(), index);
            assert_eq!(
                russian(),
                index == 2 || (index == 0 && matches!(id, 0x0419 | 0x0819))
            );
        }
    }
    assert_eq!(decode("invalid"), 0);
    assert_eq!(decode(""), 0);
}

#[test]
fn language_roundtrip() {
    let file = std::env::temp_dir().join(format!("qmode-test-{}.lang", std::process::id()));
    for index in [1, 2, 0] {
        save(&file, index).unwrap();
        assert_eq!(decode(&std::fs::read_to_string(&file).unwrap()), index);
    }
    std::fs::remove_file(file).unwrap();
}

#[test]
fn localized_language_options() {
    for (id, label) in [(0x0419, "Система"), (0x0409, "System")] {
        select(0, id);
        assert_eq!(options(), [label, "English", "Русский"]);
        assert_eq!(options().len(), CODES.len());
    }
}
