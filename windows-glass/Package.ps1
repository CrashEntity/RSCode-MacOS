# Requires PowerShell 7 and an empty staging directory.
param([Parameter(Mandatory)][string]$Runtime,[Parameter(Mandatory)][string]$LanguagePack,[Parameter(Mandatory)][string]$Binary,[Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference='Stop'
if((Get-FileHash $Runtime).Hash -ne 'BDA955378A8B51E3E4481CE4B23425F1699152D5098457753D9D64132AFF39F8'){throw 'Unexpected runtime'}
if((Get-FileHash $LanguagePack).Hash -ne 'F961CEAC443284B149CED913701934AC93462B97091843212258196AA251DE52'){throw 'Unexpected language pack'}
if((Test-Path $Destination) -and (Get-ChildItem $Destination -Force)){throw 'Use an empty staging directory'}
$ext="$Destination/data/extensions"
$user="$Destination/data/user-data/User"
New-Item -ItemType Directory -Force $ext,$user|Out-Null
& "$env:SystemRoot/System32/tar.exe" -xf $Runtime -C $Destination resources bun.exe
if($LASTEXITCODE){throw 'Runtime extraction failed'}
& "$env:SystemRoot/System32/tar.exe" -xf $LanguagePack -C $ext extension
if($LASTEXITCODE){throw 'Language pack extraction failed'}
Copy-Item "$PSScriptRoot/vscode-loc-LICENSE.md" "$ext/extension/LICENSE.md"
Rename-Item "$ext/extension" 'ms-ceintl.vscode-language-pack-ru-1.148.0-universal'
Copy-Item "$PSScriptRoot/woodfish" "$ext/local.woodfish-colors-1.0.0" -Recurse
Copy-Item "$PSScriptRoot/settings.json" "$user/settings.json"
Copy-Item "$PSScriptRoot/art/graphite.png" "$Destination/street-local.png"
Copy-Item "$PSScriptRoot/../native/crates/app/src/workbench/fonts/onest/OFL.txt" "$Destination/Onest-OFL.txt"
Copy-Item "$PSScriptRoot/../NOTICE.txt","$PSScriptRoot/../LICENSE.txt" $Destination
'{"locale":"ru"}'|Set-Content "$Destination/data/argv.json" -Encoding ascii
$p="$Destination/resources/app/product.json"
$a=Get-Content $p -Raw|ConvertFrom-Json -AsHashtable
$a.nameShort=$a.nameLong='RSCode-MacOS'
$a.applicationName='rscode-macos'
$a.dataFolderName='.rscode-macos'
$a.win32MutexName='rscode-macos'
$a.win32AppUserModelId='RSCodeMacOS.Windows'
$a.urlProtocol='rscode-macos'
$a.Remove('updateUrl')
$a|ConvertTo-Json -Depth 100|Set-Content $p -Encoding utf8
Copy-Item $Binary "$Destination/RSCode-MacOS.exe"
Copy-Item "$PSScriptRoot/languagepacks.json" "$Destination/data/user-data/"
