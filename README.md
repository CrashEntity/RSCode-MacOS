# RSCode-MacOS — VS Code в стиле macOS для Windows

**[English](#english) · [Скачать для Windows x64](https://github.com/CrashEntity/RSCode-MacOS/releases/tag/v0.1.0)**

RSCode-MacOS — независимый форк [RSCode](https://github.com/rokartur/rscode), редактора на базе VS Code, переписанного на Rust с GPUI. В этой версии для Windows панели Liquid Glass преломляют фон по краям, а Dynamic Island в заголовке переключается между музыкой и поиском.

**VS Code in macOS style for Windows.** This [RSCode](https://github.com/rokartur/rscode) fork brings Liquid Glass panels and a Dynamic Island music player to a Rust and GPUI rebuild of VS Code.

![RSCode-MacOS для Windows x64](windows-glass/art/cover.png)

Я сделал этот форк [RSCode](https://github.com/rokartur/rscode) в шутку, для себя, через **Астра 6.3**. Хотелось писать код в Windows с интерфейсом в стиле macOS, своими обоями и музыкой прямо в заголовке окна.

> Это экспериментальная сборка. За баги и просадки FPS отвечать не можем. Сохраняйте важные изменения перед обновлением.

**[Скачать для Windows x64](https://github.com/CrashEntity/RSCode-MacOS/releases/tag/v0.1.0)** · [Мой Telegram-канал](https://t.me/yanixx1337) · [Сообщить об ошибке или предложить идею](https://t.me/CrashEntity)

## Скриншоты

Нажмите на снимок, чтобы открыть его в полном размере. На этих скриншотах установлены свои обои.

| Рабочая область | Приветствие |
| --- | --- |
| [![Рабочая область](windows-glass/art/workspace.png)](windows-glass/art/workspace.png) | [![Приветствие](windows-glass/art/welcome.png)](windows-glass/art/welcome.png) |
| **Dynamic Island** | **Быстрый поиск** |
| [![Управление музыкой](windows-glass/art/player.png)](windows-glass/art/player.png) | [![Поиск файлов](windows-glass/art/search.png)](windows-glass/art/search.png) |

## Первый запуск

1. Скачайте самораспаковывающийся EXE или ZIP со страницы релиза. В обоих один и тот же редактор.
2. В EXE можно создать ярлык на рабочем столе и добавить «Открыть через RSCode-MacOS» в меню файлов и папок. Обе галочки по умолчанию сняты. ZIP не меняет настройки Windows.
3. Распакуйте в отдельную папку, доступную для записи. Оставьте рядом с приложением папки `resources`, `data` и остальные файлы.
4. Запустите `RSCode-MacOS.exe`. В приветствии нажмите **Установить/Сменить обои**, чтобы выбрать PNG или JPEG.

![Код и команды](windows-glass/art/code.png)

**Liquid Glass.** Скруглённые панели и преломление обоев по краям. По умолчанию используется тёмный фон Graphite.

**Dynamic Island.** Включите музыку и наведите курсор на капсулу. Для обложки, названия трека, перемотки и переключения используется системная медиасессия Windows через фоновый процесс Windows PowerShell. Доступные кнопки зависят от проигрывателя. Лупа открывает поиск, Esc возвращает плеер.

**Счётчик в правом нижнем углу.** FPS показывает число отрисованных кадров за секунду, MAX — самое долгое время от начала отрисовки до отправки кадра за две секунды. В простое окно обновляется реже.

## Исходники

[Сборка под Windows](windows-glass/BUILD.md) · [Документация исходного проекта](README.upstream.md) · [Лицензия](LICENSE.txt) · [Авторы и лицензии компонентов](NOTICE.txt)

Это независимый форк для Windows x64. Название MacOS относится к оформлению. Сборка не подписана, автоматические обновления отключены.

## English

### Download and run

[Download RSCode-MacOS for Windows x64](https://github.com/CrashEntity/RSCode-MacOS/releases/tag/v0.1.0). Choose the self-extracting EXE or unpack the ZIP manually. Open **RSCode-MacOS.exe** and keep the **resources** and **data** folders beside it. No installation is required. The EXE offers an optional desktop shortcut and an Open with RSCode-MacOS context menu for files and folders. Both options are off by default.

The interface defaults to Russian. The name refers to the macOS visual style. This is a standalone Windows editor with automatic updates disabled. The binaries are unsigned.

### Using the editor

- **Liquid Glass** refracts the wallpaper around rounded panel edges. Choose **Установить/Сменить обои** on the welcome screen to load a PNG or JPEG.
- **Dynamic Island** shows the current track. Hover to reveal playback controls. Windows PowerShell reads the Windows media session, so seeking and skipping depend on the player. Click the magnifying glass to search and press Esc to return to music.
- **FPS and MAX** show the frame rate and the longest render time over the last two seconds. The editor redraws less often when idle.

I made this fork for myself as a joke using Astra 6.3. This experimental build may have bugs and frame drops. Back up your work before updating.

[Telegram channel](https://t.me/yanixx1337) · [Bug reports and suggestions](https://t.me/CrashEntity) · [Build instructions](windows-glass/BUILD.md) · [Upstream RSCode](https://github.com/rokartur/rscode)
