# Windows x64

Основа релиза 0.1.0 — [RSCode 1.151.0.5](https://github.com/rokartur/rscode/releases/tag/v1.151.0.5). Подготовьте дерево upstream и окружение Rust, MSVC, Windows SDK, CMake и Zig по [инструкции исходного проекта](../README.upstream.md) и [конфигурации Windows](../.github/workflows/windows.yml). Команды ниже выполняются в PowerShell 7 из корня форка. Нужен также .NET Framework 4.x для сборки самораспаковщика.

```powershell
$ErrorActionPreference = 'Stop'
$env:CARGO_PROFILE_RELEASE_DEBUG='0'
$env:CARGO_PROFILE_RELEASE_LTO='false'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS='8'
$env:CARGO_TARGET_DIR = Join-Path $PWD 'native/target'
Push-Location native
cargo build --release --locked -p app --bin rscode -j 7
if ($LASTEXITCODE) { throw 'Cargo failed' }
Pop-Location
Invoke-WebRequest 'https://github.com/rokartur/rscode/releases/download/v1.151.0.5/RSCode-1.151.0.5-win32-x64.zip' -OutFile runtime.zip
Invoke-WebRequest 'https://open-vsx.org/api/MS-CEINTL/vscode-language-pack-ru/1.148.0/file/MS-CEINTL.vscode-language-pack-ru-1.148.0.vsix' -OutFile ru.vsix
./windows-glass/Package.ps1 ./runtime.zip ./ru.vsix ./native/target/release/rscode.exe ./portable
./windows-glass/Archive.ps1 ./portable ./dist
```

Скрипт проверяет SHA-256 исходных архивов, берёт из пакета RSCode ресурсы и Bun и добавляет локально собранный редактор. Для упаковки нужна пустая папка. Не запускайте редактор из неё до создания архива, иначе в него могут попасть настройки и история.

Изменения форка находятся в native/crates/app и в счётчике кадров native/vendor/gpui-fast. Исходный шрифт [Onest Bold](https://github.com/simpals/onest/releases/tag/2.001) и его OFL находятся в native/crates/app/src/workbench/fonts/onest. Тема Woodfish Black и её лицензия находятся в windows-glass/woodfish. Лицензия локализации — [Microsoft MIT](vscode-loc-LICENSE.md).
