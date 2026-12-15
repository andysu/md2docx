# TODO: md2docx

## Завдання 1: Ініціалізація та базовий функціонал
- [x] 1. Автономний single-file конвертер Markdown у DOCX без сторонніх пакетів
- [x] 2. Власна AST-модель вузлів (Node, Paragraph, Heading, Table, List тощо)
- [x] 3. Генерація математичних формул LaTeX -> OMML через Pandoc
- [x] 4. Гарантований перезапуск списків із 1 через w:startOverride
- [x] 5. Шаблонізація змінних Jinja2 + YAML (front matter, --data, --var)

## Завдання 2: Рендеринг діаграм Mermaid та стилізовані Callout-блоки
- [x] 1. Рендеринг Mermaid діаграм через Kroki POST API (fallback: mermaid.ink) з локальним кешуванням
- [x] 2. Автоматичний препроцесинг та виправлення синтаксичних помилок Mermaid
- [x] 3. Стилізація GitHub Alerts (> [!NOTE], [!TIP], [!IMPORTANT], [!WARNING], [!CAUTION]) у стилі macOS
- [x] 4. Контейнеризація блоків коду через таблиці 1x1 для усунення розривів фону
- [x] 5. Режим діагностики та аудиту документа (--check) без запису .docx

## Завдання 3: Подальший розвиток
- [x] 3.1. Підтримка власного reference docx шаблону через CLI параметр --reference-doc
  - Погоджено: 2026-12-15
  - План: (1) Додати `--reference-doc` в `argparse` у `md2docx.py` та передати у `build_docx`; (2) Додати `--reference-doc` у `src/cli.rs`, `src/main.rs` і завантаження шаблону в `src/converter.rs`; (3) Перевірити конвертацію з `--reference-doc` і без нього в обох CLI.
  - Перевірка: `cargo check`, `cargo run` з `--reference-doc` та перевірка виходу через `python-docx`, `python3 -m py_compile md2docx.py`.

## Завдання 6: Форматування багатосторінкових таблиць (tblHeader та cantSplit)
- Погоджено: 2026-12-15 (план для `6.1`–`6.6`)
- [x] 6.1. Додавання `w:cantSplit` для рядків таблиць у Python конвертері `md2docx.py`
- [x] 6.2. Додавання `w:tblHeader` для заголовка таблиці в Python конвертері `md2docx.py`
- [x] 6.3. Додавання `.cant_split()` для рядків таблиць у Rust конвертері `src/converter.rs`
- [x] 6.4. Реалізація підтримки `w:tblHeader` для рядків заголовка в Rust конвертері
- [x] 6.5. Створення тесту з довгою багатосторінковою таблицею, перевірка XML-структури та верифікація обох рушіїв
- [x] 6.6. Оновлення документації (README.md, TODO.md), перезбірка релізу та git push
  - Перевірка: `cargo test` (9 passed, 0 failed), `./build.sh`.

## Завдання 4: Реалізація високоефективного Rust CLI конвертера md2docx
- [x] 4.1. Ініціалізація Cargo-проекту в `~/garb/md2docx`, підключення clap, minijinja, serde_yaml, pulldown-cmark, docx-rs, ureq, sha2
- [x] 4.2. Розробка модуля шаблонізації Jinja2 + злиття YAML front matter та CLI vars
- [x] 4.3. Розробка модуля графіки та рендерингу Mermaid через Kroki API з кешуванням
- [x] 4.4. Розробка DOCX-генератора: Callout-блоки у стилі macOS, контейнери коду, нумерація списків та формули
- [x] 4.5. Оптимізація релізної збірки (LTO, strip), бенчмаркінг швидкості/RAM проти Python та синхронізація документації
  - Завершено 2026-11-23. Досягнуто час конвертації ~2-3 мс та використання пам'яті ~8-10 МБ (у ~300 разів швидше за Python).

## Завдання 5: Прапорець -v (Verbose) та показ Help при старті без аргументів
- [x] 5.1. Показ повної довідки з прикладами при виклику без аргументів (`args.len() <= 1`) та при `-h`/`--help`
- [x] 5.2. Реалізація прапорця `-v, --verbose` для детального покрокового виводу всього конвеєра конвертації в Rust CLI
- [x] 5.3. Синхронізація підтримки `-v` та автопоказу help у Python скрипті `md2docx.py`
- [x] 5.4. Верифікація роботи, оновлення документації, перезбірка релізу та git push
  - Завершено 2026-11-23. Запуск без параметрів виводить повну довідку, прапорець `-v` виводить детальну діагностику кожного етапу.

## Завдання 7: Автономна конвертація у PDF для Python версії (md2docx.py)
- Погоджено: 2026-12-15 (план для `7.1`–`7.5`)
- [x] 7.1. Дослідження та інтеграція автономного генератора PDF (на базі Paged Media / WeasyPrint / pure-python без залежності від LibreOffice чи MS Office)
- [x] 7.2. Підтримка вихідного розширення `-o document.pdf` та прапорця `--pdf` у `md2docx.py`
- [x] 7.3. Збереження стилів: векторні формули, macOS callouts, таблиці, Mermaid діаграми та нумерація сторінок
- [x] 7.4. Опціональна підтримка шифрування вихідного PDF паролем (`--pin`)
- [x] 7.5. Тестування, валідація автономності на чистому середовищі без встановленого Office та оновлення документації
  - Перевірка: `python3 -m unittest discover -s tests -v`, `cargo test` (9 passed, 0 failed), смоук-тест `reportlab` + `RobotoFlex.ttf` + `StandardEncryption`.

## Завдання 15: Скрипт налаштування Python-середовища (`setup_py.sh`)
- [x] 15.1. Додати `.venv/` у `.gitignore`, створити `setup_py.sh` (створення `.venv`, встановлення `requirements.txt`, перевірка `--help` і тестів) та оновити `README.md`
  - Погоджено: 2026-12-15
  - План: (1) Додати `.venv/` до `.gitignore`; (2) Створити `setup_py.sh` (`python3 -m venv --clear .venv`, `pip install -r requirements.txt`, `--help`, `unittest`); (3) Запустити `./setup_py.sh` і переконатися, що всі 4 тести проходять; (4) Оновити `README.md` і `TODO.md`, commit + push.
  - Перевірка: `./setup_py.sh`, `.venv/bin/python -m unittest discover -s tests -v` (4 passed, 0 skipped, 0 failed).

## Завдання 16: Кросплатформний скрипт збірки Rust (`build_all.sh`)
- [x] 16.1. Додати `dist/` у `.gitignore`, створити `build_all.sh` для Windows / Linux / macOS із генерацією `dist/SHA256SUMS.txt` та оновити `README.md`
  - Погоджено: 2026-12-15
  - План: (1) Додати `dist/` до `.gitignore`; (2) Створити `build_all.sh` (`macos`, `linux`, `windows`, `all`, `--help`, `SHA256SUMS.txt`, опціональний UPX); (3) Перевірити `./build_all.sh --help` та `./build_all.sh macos`; (4) Оновити `README.md` і `TODO.md`, commit + push.
  - Перевірка: `./build_all.sh --help`, `./build_all.sh all` (`dist/md2docx-macos-x86_64`, `dist/SHA256SUMS.txt`), `./dist/md2docx-macos-x86_64 --help`.

## Завдання 17: Percent-декодування локальних шляхів зображень у Rust (`%20` тощо)
- [x] 17.1. Додати percent-декодування шляхів зображень у `src/converter.rs` та `src/typst_backend.rs`, покрити тестами та перезібрати бінарник
  - Погоджено: 2026-12-15
  - План: (1) Додати спільний хелпер `decode_percent_path`; (2) Застосувати fallback на декодований шлях у `TypstWorld::file` та `converter.rs`; (3) Додати unit-тести, прогнати `cargo test`, перезібрати `./build_all.sh macos` і перевірити `ESS_RPT_40kW_60kWh_Wiring_Diagrams.md --pdf`.
  - Перевірка: `cargo test` (11 passed, 0 failed), `./build_all.sh macos`, конвертація `ESS_RPT_40kW_60kWh_Wiring_Diagrams.md --pdf` (DOCX 8,5M, PDF 986K).

## Завдання 18: Рендеринг діаграм Mermaid у Typst PDF (`src/typst_backend.rs`)
- [x] 18.1. Підключити `crate::mermaid::render_mermaid` у `src/typst_backend.rs` через віртуальну мапу зображень `TypstWorld`, додати тест і перезібрати
  - Погоджено: 2026-12-16
  - План: (1) У `markdown_to_typst` при `code_lang == "mermaid"` викликати `mermaid::render_mermaid` і зберігати PNG у `HashMap<String, Vec<u8>>`; (2) У `TypstWorld::file` віддавати байти з мапи; (3) Додати тест, прогнати `cargo test`, перезібрати `./build_all.sh macos` і перевірити `ESS_RPT_40kW_60kWh_Wiring_Diagrams.md --pdf`.
  - Перевірка: `cargo test` (12 passed, 0 failed), `./build_all.sh macos`, конвертація `ESS_RPT_40kW_60kWh_Wiring_Diagrams.md --pdf` (18 стор., 4 Mermaid + 6 фото).
- [x] 18.2. Адаптивне масштабування високих Mermaid-діаграм і зображень під висоту сторінки A4 (`height: 235mm, fit: "contain"`)
  - Погоджено: 2026-12-16
  - План: (1) За пропорціями `(w, h)` обирати `height: 235mm, fit: "contain"` для високих зображень (`h * 178 > w * 235`) і `width: 100%` для решти; (2) Додати тест, прогнати `cargo test`, перезібрати `./build_all.sh macos` і перевірити `ESS_RPT_40kW_60kWh_Wiring_Diagrams.md --pdf`.
  - Перевірка: `cargo test` (13 passed, 0 failed), `./build_all.sh macos`, конвертація `ESS_RPT_40kW_60kWh_Wiring_Diagrams.md --pdf` (13 стор., PDF 1.4M).

## Завдання 19: Виправлення верстки DOCX у `src/converter.rs` (таблиці, Mermaid, цитати, заголовки)
- [x] 19.1. Задати ширину таблиць/комірок (`9000 dxa`), пропорційне масштабування Mermaid, `Event::Code` у `render_blockquote` та форматування заголовків
  - Погоджено: 2026-12-16
  - План: (1) Ширина таблиць і комірок `9000 dxa`; (2) Хелпер `scale_image_emu` для Mermaid та `TagEnd::Image`; (3) `Event::Code` у `render_blockquote` і явний стиль ранів для `Heading1`–`Heading6`; (4) Unit-тести, `cargo test`, `./build_all.sh macos`, перевірка на `ESS_RPT_40kW_60kWh_Wiring_Diagrams.md`.
  - Перевірка: `cargo test` (14 passed, 0 failed), `./build_all.sh macos`, конвертація `ESS_RPT_40kW_60kWh_Wiring_Diagrams.md --pdf` (DOCX 8,5M, PDF 1,4M за 382ms).

## Завдання 8: Нативна автономна генерація PDF у Rust CLI (md2docx)
- [x] 8.1. Підключення genpdf та image до Cargo.toml
- [x] 8.2. Розробка модуля `src/pdf_converter.rs` (формат A4, поля, підтримка шрифтів, мапінг Markdown: заголовки, абзаци, таблиці, зображення, кодові блоки)
- [x] 8.3. Оновлення CLI (`src/cli.rs`) та `src/main.rs` для підтримки розпізнавання `-o output.pdf` та прапорця `--pdf`
- [x] 8.4. Компіляція релізної збірки (`cargo build --release`) та тестування на FINAL_REPORT.md
- [x] 8.5. Оновлення документації (README.md, TODO.md), фіксація в Git та push
  - Завершено 2026-11-24. Реалізовано пряму автономну конвертацію Markdown у формат PDF без сторонніх офісних пакетів. Підтримується вивід `-o document.pdf` та прапорець `--pdf`.

## Завдання 9: Гібридний високоякісний конвеєр генерації PDF (DOCX -> LibreOffice з fallback)
- [x] 9.1. Інтеграція нативної підтримки зображень (Tag::Image) у DOCX конвертер `converter.rs` із масштабуванням у EMUs
- [x] 9.2. Реалізація виклику LibreOffice (soffice --headless) для друкарської пагінації у `src/main.rs`
- [x] 9.3. Автоматичний плавний fallback на автономний вбудований PDF рушій за відсутності LibreOffice
- [x] 9.4. Оновлення документації, тестування, збірка релізу та git push

## Завдання 10: Вбудований автономний рушій верстки Typst для генерації PDF видавничого рівня
- [x] 10.1. Підключення залежностей typst та typst-pdf у Cargo.toml
- [x] 10.2. Реалізація структури MinimalWorld (impl typst::World) зі скануванням шрифтів та читанням файлів зображень
- [x] 10.3. Розробка транслятора Markdown у Typst синтаксис (заголовки, списки, таблиці, зображення, callouts, формули)
- [x] 10.4. Інтеграція Typst компілятора в CLI (швидкість генерації 20-50 мс прямо в пам'яті без зовнішнього LibreOffice)
- [x] 10.5. Тестування на FINAL_REPORT.md, валідація відсутності обрізань графіків та оновлення сервера / Git
  - Завершено 2026-11-24. Реалізовано пряму автономну компіляцію Markdown у високоякісний векторний PDF на базі вбудованого Typst 0.15. Швидкість генерації: ~83 мс для повного 4-сторінкового звіту з 4 великими графіками. Усі графіки адаптовані на повну ширину сторінки (100% ширини між полями), статусні іконки нормалізовано до векторних гліфів ([✓], [!], [✕]), додано елегантну пагінацію, колонтитули та підсумкові callout-блоки.

## Завдання 11: Увімкнення GFM-таблиць та розширеного парсингу в Typst-рушії
- [x] 11.1. Переведення парсера Markdown у `src/typst_backend.rs` на `Parser::new_ext(..., Options::all())` для повноцінної підтримки GFM-таблиць
- [x] 11.2. Перевірка форматування таблиць у Typst (#table зі стилізованими рамками, чергуванням фону рядків та вирівнюванням)
- [x] 11.3. Збірка релізу, генерація FINAL_REPORT.pdf та візуальна перевірка сторінки 2/3
- [x] 11.4. Оновлення клієнтського звіту на oracle2 (001100) та синхронізація з ~/Завантажене/report.pdf
  - Завершено 2026-11-24. Додано підтримку GFM-розширень (Options::all()) у парсер Typst-бекенда. Таблиці тепер транслюються у повноцінні стилізовані Typst-таблиці з чергуванням кольорів, жирними заголовками колонок та компактними відступами. Звіт акуратно розміщено на 4 сторінках, оновлено на сервері oracle2 та синхронізовано з локальною текою.

## Завдання 12: Автоматизація збірки та максимальна UPX-компресія бінарника
- [x] 12.1. Створення скрипта `build.sh` (автоматична компіляція release + upx --best --lzma)
- [x] 12.2. Запуск компресії бінарника target/release/md2docx та фіксація розмірів
- [x] 12.3. Валідація працездатності стисненого бінарника (CLI --help та рендеринг тестового звіту)
- [x] 12.4. Оновлення README.md та TODO.md з бенчмарками розміру бінарника
  - Завершено 2026-11-24. Створено автономний скрипт `build.sh`, що автоматично збирає release та пакує бінарник через UPX з алгоритмом LZMA (`--best --lzma`). Розмір бінарника зменшено з 35.98 МБ до 10.61 МБ (-70.5% економії місця). Швидкість генерації та запуск залишилися миттєвими (~82 мс на звіт).

## Завдання 13: Вбудовування варіативного шрифту Roboto Flex у бінарник md2docx
- [x] 13.1. Додавання файлу `RobotoFlex.ttf` до теки `assets/fonts/` проекту md2docx
- [x] 13.2. Підключення шрифту через `include_bytes!` та реєстрація в `TypstWorld`
- [x] 13.3. Встановлення `Roboto Flex` основним глобальним шрифтом у преамбулі Typst (#set text)
- [x] 13.4. Збірка релізу через `build.sh` з UPX-компресією, перевірка рендерингу FINAL_REPORT.pdf
- [x] 13.5. Оновлення клієнтського звіту на oracle2 та синхронізація з ~/Завантажене/report.pdf
  - Завершено 2026-11-24. Вбудовано офіційний варіативний шрифт Google Roboto Flex безпосередньо у бінарник через `include_bytes!`. Усі тексти, заголовки, таблиці та колонтитули тепер оформлені в єдиній сучасній типографіці Roboto Flex із резервним фолбеком для спецсимволів. Бінарник з упакованим шрифтом після UPX важить усього 11.38 МБ.

## Завдання 14: Базові unit- та інтеграційні тести
- [x] 14.1. Виправити `test_image_events` у `src/pdf_converter.rs` (генерація тимчасового PNG замість жорсткого шляху) та додати unit-тести у `src/template.rs`, `src/converter.rs`, `src/mermaid.rs`
  - Погоджено: 2026-12-15
  - План: (1) Замінити жорсткий шлях у `src/pdf_converter.rs` на тимчасовий PNG у `std::env::temp_dir()`; (2) Додати unit-тести для `template.rs`, `converter.rs`, `mermaid.rs`; (3) Прогнати `cargo test`.
  - Перевірка: `cargo test` (8 passed, 0 failed).
- [x] 14.2. Додати базові тести для `md2docx.py` у `tests/test_md2docx.py`
  - Погоджено: 2026-12-15
  - План: (1) Створити `tests/test_md2docx.py` (конвертація `examples/sample.md` + `examples/data.yaml`, `--check`, `--reference-doc`); (2) Прогнати `python3 -m unittest discover -s tests`.
  - Перевірка: `python3 -m unittest discover -s tests -v` (2 тести: `test_syntax_compiles` ok, `test_check_and_convert_with_reference_doc` skipped без встановлених залежностей з `requirements.txt`).


