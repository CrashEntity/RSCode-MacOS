param([Parameter(Mandatory)][string]$Source,[Parameter(Mandatory)][string]$Output)
$ErrorActionPreference='Stop'
$base='RSCode-MacOS-0.1.0-win-x64'
$dest=(New-Item -ItemType Directory -Force $Output).FullName
$zip="$dest/$base.zip"
$exe="$dest/$base.exe"
[IO.Compression.ZipFile]::CreateFromDirectory((Resolve-Path $Source).Path,$zip,[IO.Compression.CompressionLevel]::Optimal,$false)
& "$env:SystemRoot/Microsoft.NET/Framework64/v4.0.30319/csc.exe" /nologo /target:winexe /platform:x64 /optimize+ /r:System.IO.Compression.dll /r:System.IO.Compression.FileSystem.dll "/resource:$zip,portable.zip" "/out:$exe" "$PSScriptRoot/Unpack.cs"
if($LASTEXITCODE){throw 'EXE compilation failed'}
Get-FileHash $zip,$exe|ForEach-Object { $_.Hash.ToLowerInvariant()+'  '+[IO.Path]::GetFileName($_.Path) }|Set-Content "$dest/SHA256SUMS.txt" -Encoding ascii
