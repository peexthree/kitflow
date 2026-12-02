![KITflow Banner](.github/assets/kitflow-readme-banner-1280x320.png)

# KITflow

**KITflow** — бесплатная (MIT, Open Source) настольная утилита для Windows 10/11 (x64) в формате компактной «умной капли» (Dropzone). Выполняет обработку PDF, изображений, видео и распознавание текста (OCR) на **100% локально** без загрузки файлов в облако, без рекламы и без лимитов.

## Возможности

1. **PDF-комбайн (`modules/pdf.rs`)**
   - Склейка PDF и изображений (`JPG`, `PNG`, `WebP`, `HEIC`, `AVIF`, `BMP`, `TIFF`) в один PDF с переупорядочиванием списка.
   - Итеративное сжатие PDF под целевой лимит (`2 / 5 / 10 МБ`) через Ghostscript (`/ebook` → `/screen` → 150 / 110 / 72 DPI).
   - Разбиение PDF на отдельные файлы `.pdf` или изображения `.png`.
   - Защита сканов: диагональный полупрозрачный водяной знак с кириллицей и опциональным сплющиванием страниц в растр.
2. **ИИ-удаление фона (`modules/bg_remove.rs`)**
   - Локальный инференс модели **IS-Net** (`isnet-general-use.onnx`, Apache 2.0) через `ort` (CPU + опционально DirectML GPU).
   - Сохранение оригинального HD/4K-разрешения: прозрачный `PNG` или заливка белым фоном `#FFFFFF` (`JPG`) с выравниванием отступов.
3. **Умное сжатие видео и аудио (`modules/video.rs`)**
   - Точный 2-pass расчёт битрейта `libx264` под пресеты `10 МБ (Discord)`, `25 МБ (Почта)`, `50 МБ (Telegram)` или свой лимит в МБ с автопонижением разрешения до 480p/360p.
   - Извлечение аудиодорожки в `MP3 192 kbps`.
   - Генерация оптимизированного `GIF` (`palettegen` + `paletteuse`, 15 fps, до 640px).
   - Быстрый ремукс/перекодирование в стандартный `MP4` (H.264/AAC).
4. **Конвертер и очистка метаданных (`modules/converter.rs`)**
   - Пакетная конвертация `HEIC`, `WebP`, `AVIF`, `PNG`, `JPG`, `BMP`, `TIFF` с настройкой качества.
   - Полная очистка EXIF/GPS-метаданных (без потери качества для JPEG/PNG/WebP/видео).
5. **Мгновенный OCR (`modules/ocr.rs`)**
   - Встроенный в ОС движок `Windows.Media.Ocr` (0 МБ дополнительного веса).
   - Захват области экрана по хоткею `Alt+Shift+T` (оверлей с защитой `WDA_EXCLUDEFROMCAPTURE` и Per-Monitor DPI) или распознавание перетащенного изображения с мгновенным копированием в буфер обмена.

## Ленивые внешние компоненты

Хранятся в `%LOCALAPPDATA%\KITflow\runtime\` и загружаются однократно при первом вызове соответствующей функции с проверкой `SHA-256`:
- `ffmpeg.exe` + `ffprobe.exe`
- `gswin64c.exe` (Ghostscript)
- `isnet-general-use.onnx` (Apache 2.0) + `onnxruntime.dll` (DirectML/CPU)

## Разработка и сборка

Требуются Node.js 22+, Rust 1.80+ (`x86_64-pc-windows-msvc`) и Windows 10/11 SDK.

```powershell
npm install
npm test
npm run build
npx tauri dev
```

Сборка NSIS-установщика и Portable-версии:

```powershell
npx tauri build --bundles nsis
npm run build:portable
```

В Portable-режиме (наличие файла `.portable` рядом с `KITflow.exe`) все настройки (`settings.json`), статистика (`stats.json`), кэш WebView2 (`webview_data/`) и скачиваемые движки (`runtime/`) хранятся полностью автономно в папке программы.

Релизная сборка и публикация на GitHub Releases настроены в [`.github/workflows/release.yml`](.github/workflows/release.yml) по тегу `v*.*.*`.
Сборка CI и зеркалирование внешних бинарников: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) и [`.github/workflows/mirror-deps.yml`](.github/workflows/mirror-deps.yml) для репозитория [peexthree/kitflow](https://github.com/peexthree/kitflow).
