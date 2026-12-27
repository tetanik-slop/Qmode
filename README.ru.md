<p align="center"><a href="README.md">English</a> &nbsp; / &nbsp; <strong>Русский</strong></p>
<h1 align="center"><img src="docs/qmode.png" width="36" alt=""> QMode</h1>

**Ноутбук греется и шумит даже при работе в браузере?** Включите профиль "Тихий". QMode отключит турборежим процессора. Это может снизить энергопотребление, нагрев и шум вентиляторов. Для игр или монтажа можно вернуть производительность одним сочетанием клавиш.

<p align="center">
  <a href="https://github.com/tetanik-slop/Qmode/releases"><img src="docs/download-ru.png" width="344" alt="Скачать QMode для Windows x64 в разделе Releases"></a><br>
  <sub>ZIP-архив · Установка не нужна</sub>
</p>

## Как начать

1. Нажмите "Скачать для Windows". В разделе **Assets** последнего выпуска выберите ZIP-архив с пометкой **windows-x64**, распакуйте его и запустите **QMode.exe**.
2. Нажмите правой кнопкой на **Q** рядом с часами и выберите **"Тихий"**. Если значка нет, раскройте скрытые значки.
3. Для смены профиля нажмите <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Q</kbd> или щёлкните по **Q** левой кнопкой.

<p align="center"><img src="docs/profiles-ru.png" width="828" alt="Настройка частоты и турборежима для трёх профилей"><br><sub>Окно настроек</sub></p>

QMode пригодится, если у ноутбука нет фирменной утилиты или вас не устраивают её режимы.

**QMode написан на Rust и оптимизирован для работы в фоне.** Программа ждёт событий Windows, а виджет частоты опрашивает процессор только пока открыт.

<details>
<summary><strong>Дополнительные возможности и горячие клавиши</strong></summary>

| Сочетание | Действие |
| --- | --- |
| Ctrl + Alt + Q | Перейти к следующему профилю |
| Ctrl + Alt + F10 | Развернуть игру в окне на весь экран без рамок или вернуть рамки |
| Ctrl + Alt + F11 | Переключиться между двумя разрешениями основного экрана |
| Ctrl + Alt + M | Показать или скрыть виджет с примерной частотой процессора |

В настройках можно изменить сочетания клавиш и разрешения, выбрать отдельный профиль для батареи, включить автозапуск и уведомления о подключении и отключении зарядки. Язык интерфейса выбирается автоматически или вручную. Доступны русский и английский.

</details>

<details>
<summary><strong>Для каких ноутбуков может подойти QMode</strong></summary>

Найдите свою модель через **Ctrl + F**. Список для ориентира, совместимость на перечисленных моделях не проверена. QMode рассчитан на Windows x64. Результат зависит от процессора, прошивки и доступных настроек питания Windows.

Вариантов одной модели может быть несколько. В Windows точное название можно посмотреть через **Win + R** → **msinfo32** → **Модель**.

**Acer**

Aspire 3 A315-24P, Aspire 5 A515-56, Aspire 5 A515-57, Swift 3 SF314-512, Swift Go 14 SFG14-71, Swift X SFX14-41G, Nitro 5 AN515-45, Nitro 5 AN515-57, Nitro 5 AN515-58, Nitro V 15 ANV15-51, Predator Helios 300 PH315-54, Predator Helios Neo 16 PHN16-71

**ASUS**

Zenbook 14 UX3402, Zenbook 14 OLED UX3405, Vivobook 15 X1504, Vivobook 16 X1605, TUF Gaming A15 FA506, TUF Gaming A15 FA507NV, TUF Gaming F15 FX506, TUF Gaming F15 FX507, TUF Gaming A17 FA707, ROG Zephyrus G14 GA401, ROG Zephyrus G14 GA402, ROG Zephyrus G16 GU605, ROG Strix G15 G513, ROG Strix G16 G614, ROG Strix SCAR 18 G834

**Dell**

Inspiron 15 3520, Inspiron 16 5620, Latitude 5420, Latitude 5430, Latitude 7440, XPS 13 9310, XPS 13 Plus 9320, XPS 15 9520, XPS 15 9530, XPS 17 9730, G15 5511, G15 5520, G15 5530, G16 7630

**Alienware**

m15 R6, m15 R7, m16 R1, m16 R2, m18 R1, x14 R2, x16 R1

**HONOR**

MagicBook 14, MagicBook 15, MagicBook 16, MagicBook X 14, MagicBook X 15, MagicBook X 16, MagicBook X 14 Pro, MagicBook X 16 Pro, MagicBook Pro 16

**HP**

Pavilion 14, Pavilion 15, Pavilion Plus 14, Pavilion Aero 13, ENVY x360 13, ENVY x360 15, Spectre x360 14, EliteBook 840 G8, ProBook 450 G9, Victus 15, Victus 16, OMEN 15, OMEN 16, OMEN 17, OMEN Transcend 14

**HUAWEI**

MateBook 13, MateBook 14, MateBook 14s, MateBook 16, MateBook 16s, MateBook D 14, MateBook D 15, MateBook D 16, MateBook X Pro

**Lenovo**

Legion 5 15ACH6H, Legion 5 15ARH7H, Legion 5 15IAH7H, Legion 5 Pro 16ACH6H, Legion 5 Pro 16ARH7H, Legion Pro 5 16IRX8, Legion Slim 5 16APH8, Legion 7 16ACHg6, Legion Pro 7 16IRX8H, LOQ 15IRH8, LOQ 15APH8, LOQ 15IRX9, LOQ 16IRH8, IdeaPad Gaming 3 15ACH6, IdeaPad 5 15ALC05, IdeaPad Slim 5 14ABR8, Yoga Slim 7 14ARE05, ThinkBook 14 G4 IAP, ThinkPad T480, ThinkPad T14 Gen 3, ThinkPad E14 Gen 4, ThinkPad X1 Carbon Gen 10

**MSI**

GF63 Thin 11SC, Thin GF63 12VE, Thin 15 B12UC, Katana GF66 11UC, Katana 15 B13V, Katana 17 B13V, Cyborg 15 A12V, Bravo 15 C7V, Pulse GL66, Raider GE78 HX, Stealth 16 Studio, Modern 14, Modern 15, Prestige 14 Evo

**Razer**

Blade 14, Blade 15, Blade 16, Blade 17, Blade 18, Blade Stealth 13

**Xiaomi**

Mi Notebook Air 13.3, Mi Notebook Pro 15.6, Mi Notebook Pro 14, Xiaomi Book Pro 14, Xiaomi Book Pro 16, RedmiBook 13, RedmiBook 14, RedmiBook 16, Redmi Book Pro 14, Redmi Book Pro 15, Redmi Book Pro 16, Redmi G, Redmi G Pro

</details>

Нашли ошибку? Нажмите на значок жука в правом верхнем углу окна настроек или [заполните форму на GitHub](https://github.com/tetanik-slop/Qmode/issues/new?template=bug.md).

## Другие мои проекты

**PC64** - сбор информации о ПК.

[Лицензия MIT](LICENSE)
