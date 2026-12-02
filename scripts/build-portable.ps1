param(
    [switch]$Full,
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $SkipBuild) {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    npx tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) { throw "Cargo/Tauri build failed" }
}

$exePath = Join-Path $root "src-tauri\target\release\KITflow.exe"
if (-not (Test-Path $exePath)) {
    throw "KITflow.exe not found at $exePath"
}

$outRoot = Join-Path $root "dist-release"
New-Item -ItemType Directory -Force -Path $outRoot | Out-Null

# Standalone single-file Portable EXE (auto-detects portable mode by filename)
$singlePortableExe = Join-Path $outRoot "KITflow_x64-portable.exe"
Copy-Item $exePath $singlePortableExe -Force

$portableDirName = if ($Full) { "KITflow_x64-portable-full" } else { "KITflow_x64-portable" }
$portableDir = Join-Path $outRoot $portableDirName
if (Test-Path $portableDir) {
    Remove-Item -Recurse -Force $portableDir
}
New-Item -ItemType Directory -Force -Path $portableDir | Out-Null

Copy-Item $exePath (Join-Path $portableDir "KITflow.exe")
Set-Content -Path (Join-Path $portableDir ".portable") -Value "portable" -NoNewline

$readmeText = @"
KITflow Portable (Windows x64)
==============================

Полностью автономная переносная версия KITflow:
- Настройки (settings.json), статистика (stats.json), кэш WebView2 (webview_data\)
  и скачанные движки (runtime\) сохраняются рядом с KITflow.exe.
- Не требует установки и прав администратора.
- Поддерживает автоматическое обновление с сохранением настроек и движков.
"@
Set-Content -Path (Join-Path $portableDir "README-Portable.txt") -Value $readmeText -Encoding UTF8

if ($Full) {
    $localRuntime = Join-Path $env:LOCALAPPDATA "KITflow\runtime"
    $destRuntime = Join-Path $portableDir "runtime"
    if (Test-Path $localRuntime) {
        Copy-Item -Recurse -Force $localRuntime $destRuntime
    } else {
        Write-Warning "Папка $localRuntime не найдена — сначала загрузите движки или используйте Lite Portable."
    }
}

$zipPath = Join-Path $outRoot "$portableDirName.zip"
if (Test-Path $zipPath) {
    Remove-Item -Force $zipPath
}

$filesToZip = Get-ChildItem -Path $portableDir -Force | Select-Object -ExpandProperty FullName
Compress-Archive -Path $filesToZip -DestinationPath $zipPath -Force

$zipSizeMb = [Math]::Round((Get-Item $zipPath).Length / 1MB, 2)
$exeSizeMb = [Math]::Round((Get-Item $singlePortableExe).Length / 1MB, 2)
Write-Output "Single Portable EXE: $singlePortableExe ($exeSizeMb MB)"
Write-Output "Portable folder:     $portableDir"
Write-Output "Portable ZIP:        $zipPath ($zipSizeMb MB)"
