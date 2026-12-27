pub fn topics() -> [&'static str; 4] {
    if crate::lang::russian() {
        ["Основное", "Лимит частоты", "Турборежим", "Язык и запуск"]
    } else {
        [
            "Basics",
            "Frequency limit",
            "Turbo Boost",
            "Language and startup",
        ]
    }
}
pub const TOP: i32 = 166;
pub const HEIGHT: i32 = 268;
type Row = (&'static str, &'static str);

pub fn sections(topic: usize) -> &'static [Row] {
    if !crate::lang::russian() {
        return english(topic);
    }
    match topic {
        1 => &[
            ("Стандартное  /  DEFAULT",
             "Возвращает лимит, который QMode сохранил для этой схемы питания.\nДля сети, батареи и разных классов ядер значения могут отличаться."),
            ("Без лимита  /  NO LIMIT",
             "Снимает лимит Windows для обоих классов ядер. 0 МГц означает отсутствие лимита.\nЕсли лимита не было, результат совпадёт при одинаковой настройке турборежима."),
            ("Если в Windows стоял лимит 3,0 ГГц",
             "\"Стандартное\" вернёт 3,0 ГГц. \"Без лимита\" позволит превысить 3,0 ГГц, если это возможно."),
            ("Свой лимит от 1,0 до 6,0 ГГц",
             "Это верхняя граница. Частота зависит от нагрузки, нагрева, питания и модели CPU."),
        ],
        2 => &[
            ("Отключён", "Без ускорения выше базовой частоты. Подходит, когда важны тишина и низкий нагрев."),
            ("Включён", "Процессор может ускоряться под нагрузкой в пределах выбранного лимита."),
            ("Агрессивный", "Windows запрашивает больше производительности. Вентилятор может шуметь сильнее."),
            ("Эффективно включённый", "Обычное ускорение с приоритетом экономии энергии."),
            ("Эффективно агрессивный", "Активное ускорение с учётом расхода энергии."),
            ("Агрессивный при гарантированном", "Как режим 02, с учётом гарантированного уровня производительности."),
            ("Эффективно агрессивный при гарантированном", "Как режим 05, с экономией энергии. На некоторых ПК разница между режимами незаметна."),
        ],
        3 => &[
            ("Язык интерфейса",
             "Выберите язык справа внизу. Режим \"Система\" учитывает язык интерфейса Windows.\nЕсли Windows на русском, QMode тоже будет на русском. В остальных случаях - на английском."),
            ("Автозапуск и перенос",
             "Чтобы запускать QMode при входе в Windows, включите автозапуск внизу окна.\nПеред переносом отключите его и выберите \"Выход\" в трее. В новой папке включите его снова."),
            ("Что меняет кнопка \"По умолчанию\"",
             "Сбрасывает профили, клавиши, разрешения и уведомления. Отключает управление батареей.\nЯзык и автозапуск сохраняются."),
            ("Где хранятся настройки",
             "Настройки и язык сохраняются в %LOCALAPPDATA%.\nСохраните файлы QMode с расширением .limits для возврата исходных лимитов частоты."),
        ],
        _ => &[
            ("QMode меняет штатные настройки питания Windows",
             "QMode не разгоняет процессор и не управляет скоростью вращения вентиляторов."),
            ("Как сменить профиль",
             "Нажмите Q в трее или используйте горячую клавишу. Правый щелчок по Q открывает меню."),
            ("Что происходит на батарее",
             "Без галочки управляет Windows. \"Как от сети\" копирует сетевой профиль."),
            ("Игры и экран",
             "Игра без рамки занимает весь экран. Смена разрешения затрагивает только основной монитор."),
            ("Как посмотреть частоту CPU",
             "Включите виджет в трее. Он показывает примерную частоту. Игра может скрывать виджет."),
        ],
    }
}

fn english(topic: usize) -> &'static [Row] {
    match topic {
        1 => &[
            ("Default / DEFAULT", "Restores the original Windows limit saved for this power plan.\nAC and battery limits can differ, as can limits for different core types."),
            ("No limit / NO LIMIT", "Removes the Windows frequency cap for both core types. Zero MHz means no limit.\nIf there was no cap, both options give the same result with the same Turbo Boost mode."),
            ("Example: Windows originally limited the CPU to 3.0 GHz", "Default restores 3.0 GHz. No limit lets the CPU go higher if conditions allow."),
            ("Custom limit from 1.0 to 6.0 GHz", "This is a ceiling. Actual speed depends on load, temperature, power and your CPU."),
        ],
        2 => &[
            ("Disabled", "Prevents boosting above base frequency. This can reduce heat and noise."),
            ("Enabled", "Allows the CPU to boost under load within the selected frequency limit."),
            ("Aggressive", "Requests more performance. The fan may get louder."),
            ("Efficient enabled", "Allows boosting while prioritizing energy efficiency."),
            ("Efficient aggressive", "Requests high performance while accounting for energy use."),
            ("Aggressive at guaranteed performance", "Like mode 02, with a threshold based on the guaranteed performance level."),
            ("Efficient aggressive at guaranteed performance", "Like mode 05, with an efficiency preference. Some PCs treat several modes alike."),
        ],
        3 => &[
            ("Display language",
             "Select a language at the bottom right. System uses Russian when Windows is in Russian\nand English for all other Windows display languages."),
            ("Startup and moving QMode",
             "Enable Start with Windows to launch QMode when you sign in. Before moving QMode, turn it off\nand choose Exit in the tray menu. Enable it again from the new folder."),
            ("What Restore defaults changes",
             "Resets profiles, shortcuts, resolutions and notifications. Turns off battery management.\nYour language and startup preferences stay the same."),
            ("Where settings are stored",
             "Settings and language preferences are stored in %LOCALAPPDATA%.\nKeep the QMode .limits files to restore your original frequency limits."),
        ],
        _ => &[
            ("QMode uses Windows power settings", "QMode does not overclock your CPU or control fan speed."),
            ("Switch profiles", "Click Q in the system tray or use the shortcut. Right-click Q to open the menu."),
            ("On battery", "Windows stays in control unless you enable battery management. Match AC copies your AC profile."),
            ("Games and display", "Borderless mode fills the screen. The resolution shortcut only changes the main display."),
            ("Check CPU frequency", "Turn on the widget in the tray menu. It estimates CPU speed. Some games may hide it."),
        ],
    }
}

#[test]
fn help_fits_and_covers_boost_modes() {
    for lang in [1, 2] {
        crate::lang::select(lang, 0);
        for topic in 0..topics().len() {
            let rows = sections(topic);
            let pitch = HEIGHT as usize / rows.len();
            for (i, &(title, body)) in rows.iter().enumerate() {
                let height = 19 + 18 * body.lines().count();
                assert!(title.chars().count() <= 60);
                assert!(i * pitch + height <= HEIGHT as usize);
                assert!(height <= pitch, "{title}");
            }
        }
        assert!(sections(2).iter().map(|r| r.0).eq(crate::modes::boost()));
    }
}
