import type { AppLanguage } from '../types/ipc';

export interface Translations {
  appName: string;
  tagline: string;
  pinWindow: string;
  unpinWindow: string;
  screenOcr: string;
  settings: string;
  changelog: string;
  support: string;
  dropHere: string;
  dropHint: string;
  pickFiles: string;
  addMore: string;
  clearList: string;
  reorderHint: string;
  moveUp: string;
  moveDown: string;
  removeFile: string;
  filesCount: (n: number) => string;
  unsupportedMix: string;
  actionsTitle: string;
  // Actions
  pdfCompress: string;
  pdfWatermark: string;
  pdfSplit: string;
  pdfMerge: string;
  bgRemovePng: string;
  bgRemoveWhite: string;
  convertImages: string;
  imagesToPdf: string;
  stripExif: string;
  ocrImage: string;
  videoCompress: string;
  videoToMp4: string;
  videoToMp3: string;
  videoToGif: string;
  videoStripMeta: string;
  videoMute: string;
  videoTrim: string;
  officeToPdf: string;
  createZip: string;
  // Action options
  targetLimit: string;
  customMb: string;
  discordPreset: string;
  mailPreset: string;
  telegramPreset: string;
  watermarkLabel: string;
  watermarkDefault: (dateStr: string) => string;
  flattenPdf: string;
  flattenHint: string;
  splitAsPdf: string;
  splitAsPng: string;
  pageRangeLabel: string;
  pageRangePlaceholder: string;
  formatLabel: string;
  qualityLabel: string;
  maxDimLabel: string;
  maxDimOriginal: string;
  trimStartLabel: string;
  trimEndLabel: string;
  trimHint: string;
  pasteHint: string;
  runAction: string;
  // Progress & Results
  processing: string;
  processedProgress: (cur: number, total: number) => string;
  cancel: string;
  cancelling: string;
  cancelledTitle: string;
  doneTitle: (count: number) => string;
  savedSummary: (inMb: string, outMb: string, pct: number) => string;
  noSizeReduction: (outMb: string) => string;
  skippedTitle: string;
  revealInExplorer: string;
  copyFilesClipboard: string;
  copiedFilesToast: string;
  doneButton: string;
  // Dependency modal
  depTitle: string;
  depDesc: (toolName: string, sizeLabel: string) => string;
  depVerifying: string;
  depExtracting: string;
  depError: string;
  retry: string;
  // Support footer & modal
  footerBanner: (count: number, mb: string) => string;
  treatAuthor: string;
  hideForever: string;
  supportTitle: string;
  supportGoalTitle: string;
  supportGoalDesc: string;
  rfMethods: string;
  globalMethods: string;
  cryptoMethods: string;
  copyAddress: string;
  copied: string;
  close: string;
  // Settings
  settingsTitle: string;
  languageLabel: string;
  outputFolderLabel: string;
  sameFolderOption: string;
  customFolderOption: string;
  chooseFolder: string;
  hotkeyLabel: string;
  autostartLabel: string;
  directMlLabel: string;
  directMlHint: string;
  checkUpdates: string;
  checkingUpdates: string;
  upToDate: string;
  portableBadge: string;
  save: string;
  // Update banner
  updateAvailable: (ver: string) => string;
  whatsNew: string;
  updateNow: string;
  updating: string;
  // Changelog
  changelogTitle: string;
  // OCR
  ocrPreviewTitle: string;
  ocrCopied: string;
  ocrMissingRu: string;
  openWinLangSettings: string;
  copyText: string;
  ocrEmpty: string;
}

export const TRANSLATIONS: Record<AppLanguage, Translations> = {
  ru: {
    appName: 'KITflow',
    tagline: '100% локально · без рекламы и облака',
    pinWindow: 'Поверх всех окон',
    unpinWindow: 'Открепить окно',
    screenOcr: 'Распознать текст с экрана',
    settings: 'Настройки',
    changelog: 'История изменений',
    support: 'Поддержать проект',
    dropHere: 'Перетащите файлы сюда',
    dropHint: 'PDF, Word/Excel/PPT, фото или видео',
    pickFiles: 'Выбрать файлы',
    addMore: 'Добавить',
    clearList: 'Очистить',
    reorderHint: 'Перетаскивайте файлы за ручку или используйте стрелки для порядка',
    moveUp: 'Переместить вверх',
    moveDown: 'Переместить вниз',
    removeFile: 'Убрать из списка',
    filesCount: (n) => `${n} ${n === 1 ? 'файл' : n < 5 ? 'файла' : 'файлов'}`,
    unsupportedMix:
      'Смешаны несовместимые типы файлов (например, видео и PDF). Очистите список или выберите файлы одного типа.',
    actionsTitle: 'Выберите действие',
    pdfCompress: 'Сжать под лимит',
    pdfWatermark: 'Водяной знак на скан',
    pdfSplit: 'Разбить на страницы',
    pdfMerge: 'Склеить в один PDF',
    bgRemovePng: 'Убрать фон (PNG)',
    bgRemoveWhite: 'Убрать фон на белый (JPG)',
    convertImages: 'Конвертировать',
    imagesToPdf: 'Собрать в один PDF',
    stripExif: 'Очистить EXIF',
    ocrImage: 'Распознать текст',
    videoCompress: 'Сжать под лимит',
    videoToMp4: 'В MP4',
    videoToMp3: 'Извлечь MP3',
    videoToGif: 'В GIF',
    videoStripMeta: 'Очистить метаданные',
    videoMute: 'Удалить звук',
    videoTrim: 'Обрезать видео',
    officeToPdf: 'Документ в PDF',
    createZip: 'Упаковать в ZIP',
    targetLimit: 'Целевой размер',
    customMb: 'Свой (МБ)',
    discordPreset: '10 МБ (Discord)',
    mailPreset: '25 МБ (Почта)',
    telegramPreset: '50 МБ (Telegram)',
    watermarkLabel: 'Текст водяного знака',
    watermarkDefault: (dateStr) => `Копия для [организация], ${dateStr}`,
    flattenPdf: 'Сплющить страницы (защита от удаления)',
    flattenHint: 'Растеризует страницы, чтобы текст и водяной знак нельзя было выделить или удалить.',
    splitAsPdf: 'Отдельные PDF',
    splitAsPng: 'Картинки PNG',
    pageRangeLabel: 'Диапазон страниц (необязательно)',
    pageRangePlaceholder: 'Напр.: 1-3, 5 (пусто — все)',
    formatLabel: 'Формат',
    qualityLabel: 'Качество',
    maxDimLabel: 'Макс. сторона',
    maxDimOriginal: 'Оригинал',
    trimStartLabel: 'Начало (сек / мм:сс)',
    trimEndLabel: 'Конец (сек / мм:сс)',
    trimHint: 'Быстрая обрезка без потери качества (по ключевым кадрам).',
    pasteHint: 'Можно перетащить папку или нажать Ctrl+V для вставки скриншота',
    runAction: 'Запустить',
    processing: 'Обработка...',
    processedProgress: (cur, total) => `Обработано ${cur} из ${total}`,
    cancel: 'Отменить',
    cancelling: 'Отмена...',
    cancelledTitle: 'Операция отменена',
    doneTitle: (count) => `Готово: ${count} ${count === 1 ? 'файл' : count < 5 ? 'файла' : 'файлов'}`,
    savedSummary: (inMb, outMb, pct) => `${inMb} МБ сжато до ${outMb} МБ, минус ${pct}%`,
    noSizeReduction: (outMb) => `Итоговый размер: ${outMb} МБ`,
    skippedTitle: 'Пропущенные файлы',
    revealInExplorer: 'Показать в папке',
    copyFilesClipboard: 'Копировать файл в буфер',
    copiedFilesToast: 'Скопировано! Можно вставить через Ctrl+V',
    doneButton: 'Готово',
    depTitle: 'Одноразовая загрузка движка',
    depDesc: (toolName, sizeLabel) =>
      `Скачиваем локальный движок ${toolName} (${sizeLabel}) один раз. Дальше всё будет работать без интернета.`,
    depVerifying: 'Проверка SHA-256 контрольной суммы...',
    depExtracting: 'Распаковка компонентов...',
    depError: 'Ошибка загрузки движка',
    retry: 'Повторить',
    footerBanner: (count, mb) =>
      `Обработано ${count} файлов, сэкономлено ${mb} МБ без подписок. Проект живет на вашей поддержке —`,
    treatAuthor: 'Угостить автора',
    hideForever: 'Скрыть навсегда',
    supportTitle: 'Поддержать KITflow',
    supportGoalTitle: 'Цель: сертификат цифровой подписи Windows',
    supportGoalDesc:
      'Собираем на сертификат цифровой подписи Windows, чтобы убрать предупреждение SmartScreen при запуске.',
    rfMethods: 'Для РФ',
    globalMethods: 'Международные',
    cryptoMethods: 'Криптовалюта (копировать адрес)',
    copyAddress: 'Скопировать',
    copied: 'Скопировано',
    close: 'Закрыть',
    settingsTitle: 'Настройки',
    languageLabel: 'Язык интерфейса',
    outputFolderLabel: 'Папка сохранения',
    sameFolderOption: 'В ту же папку, где исходный файл',
    customFolderOption: 'Выбранная папка',
    chooseFolder: 'Выбрать...',
    hotkeyLabel: 'Хоткей экранного OCR',
    autostartLabel: 'Запускать вместе с Windows',
    directMlLabel: 'Ускорение GPU (DirectML) для ИИ-удаления фона',
    directMlHint: 'Быстрее на видеокартах Windows; если возникнет сбой, используется CPU.',
    checkUpdates: 'Проверить обновления',
    checkingUpdates: 'Проверка...',
    upToDate: 'Установлена последняя версия',
    portableBadge: 'Portable-режим',
    save: 'Сохранить',
    updateAvailable: (ver) => `Доступно обновление v${ver}`,
    whatsNew: 'Что нового',
    updateNow: 'Обновить',
    updating: 'Установка обновления...',
    changelogTitle: 'История изменений',
    ocrPreviewTitle: 'Распознанный текст',
    ocrCopied: 'Текст скопирован в буфер обмена (Ctrl+V)',
    ocrMissingRu:
      'В Windows не установлен языковой OCR-пакет для русского языка. Установите русский язык в параметрах Windows.',
    openWinLangSettings: 'Параметры языка Windows',
    copyText: 'Скопировать текст',
    ocrEmpty: 'Текст на выбранной области не найден.',
  },
  en: {
    appName: 'KITflow',
    tagline: '100% local · no ads, no cloud',
    pinWindow: 'Always on top',
    unpinWindow: 'Unpin window',
    screenOcr: 'Capture screen text (OCR)',
    settings: 'Settings',
    changelog: 'Changelog',
    support: 'Support project',
    dropHere: 'Drop files here',
    dropHint: 'PDF, Word/Excel/PPT, images or videos',
    pickFiles: 'Choose files',
    addMore: 'Add more',
    clearList: 'Clear',
    reorderHint: 'Drag handles or use arrow buttons to reorder items',
    moveUp: 'Move up',
    moveDown: 'Move down',
    removeFile: 'Remove file',
    filesCount: (n) => `${n} ${n === 1 ? 'file' : 'files'}`,
    unsupportedMix:
      'Incompatible file types mixed (e.g. video + PDF). Clear the list or keep one media group.',
    actionsTitle: 'Choose action',
    pdfCompress: 'Compress to target',
    pdfWatermark: 'Watermark scan',
    pdfSplit: 'Split pages',
    pdfMerge: 'Merge into PDF',
    bgRemovePng: 'Remove BG (PNG)',
    bgRemoveWhite: 'Remove BG + White (JPG)',
    convertImages: 'Convert',
    imagesToPdf: 'Combine into PDF',
    stripExif: 'Strip EXIF',
    ocrImage: 'Extract text (OCR)',
    videoCompress: 'Compress to limit',
    videoToMp4: 'Convert to MP4',
    videoToMp3: 'Extract MP3',
    videoToGif: 'Make GIF',
    videoStripMeta: 'Strip metadata',
    videoMute: 'Remove audio',
    videoTrim: 'Trim video',
    officeToPdf: 'Convert to PDF',
    createZip: 'Archive to ZIP',
    targetLimit: 'Target size',
    customMb: 'Custom (MB)',
    discordPreset: '10 MB (Discord)',
    mailPreset: '25 MB (Email)',
    telegramPreset: '50 MB (Telegram)',
    watermarkLabel: 'Watermark text',
    watermarkDefault: (dateStr) => `Copy for [organization], ${dateStr}`,
    flattenPdf: 'Flatten pages (prevent removal)',
    flattenHint: 'Rasterizes pages so text and watermark cannot be selected or removed.',
    splitAsPdf: 'Separate PDFs',
    splitAsPng: 'PNG images',
    pageRangeLabel: 'Page range (optional)',
    pageRangePlaceholder: 'e.g. 1-3, 5 (empty = all)',
    formatLabel: 'Format',
    qualityLabel: 'Quality',
    maxDimLabel: 'Max dimension',
    maxDimOriginal: 'Original',
    trimStartLabel: 'Start (sec / mm:ss)',
    trimEndLabel: 'End (sec / mm:ss)',
    trimHint: 'Fast lossless cut by keyframes without re-encoding.',
    pasteHint: 'Drop a folder or press Ctrl+V to paste a screenshot',
    runAction: 'Run',
    processing: 'Processing...',
    processedProgress: (cur, total) => `Processed ${cur} of ${total}`,
    cancel: 'Cancel',
    cancelling: 'Cancelling...',
    cancelledTitle: 'Operation cancelled',
    doneTitle: (count) => `Done: ${count} ${count === 1 ? 'file' : 'files'}`,
    savedSummary: (inMb, outMb, pct) => `${inMb} MB compressed to ${outMb} MB (-${pct}%)`,
    noSizeReduction: (outMb) => `Output size: ${outMb} MB`,
    skippedTitle: 'Skipped files',
    revealInExplorer: 'Show in folder',
    copyFilesClipboard: 'Copy file to clipboard',
    copiedFilesToast: 'Copied! Ready to paste with Ctrl+V',
    doneButton: 'Done',
    depTitle: 'One-time engine download',
    depDesc: (toolName, sizeLabel) =>
      `Downloading local ${toolName} engine (${sizeLabel}) once. Everything works offline afterwards.`,
    depVerifying: 'Verifying SHA-256 checksum...',
    depExtracting: 'Extracting components...',
    depError: 'Download error',
    retry: 'Retry',
    footerBanner: (count, mb) =>
      `${count} files processed, ${mb} MB saved with zero subscriptions. Community-supported —`,
    treatAuthor: 'Buy a coffee',
    hideForever: 'Hide forever',
    supportTitle: 'Support KITflow',
    supportGoalTitle: 'Goal: Windows Code Signing Certificate',
    supportGoalDesc:
      'Raising funds for a Windows code-signing certificate to remove SmartScreen warnings on first launch.',
    rfMethods: 'Russia',
    globalMethods: 'International',
    cryptoMethods: 'Crypto (copy address)',
    copyAddress: 'Copy',
    copied: 'Copied',
    close: 'Close',
    settingsTitle: 'Settings',
    languageLabel: 'Interface language',
    outputFolderLabel: 'Output folder',
    sameFolderOption: 'Same folder as source file',
    customFolderOption: 'Custom folder',
    chooseFolder: 'Browse...',
    hotkeyLabel: 'Screen OCR hotkey',
    autostartLabel: 'Launch with Windows',
    directMlLabel: 'GPU acceleration (DirectML) for AI background removal',
    directMlHint: 'Faster on Windows GPUs; automatically falls back to CPU on errors.',
    checkUpdates: 'Check for updates',
    checkingUpdates: 'Checking...',
    upToDate: 'You are on the latest version',
    portableBadge: 'Portable mode',
    save: 'Save',
    updateAvailable: (ver) => `Update v${ver} available`,
    whatsNew: "What's new",
    updateNow: 'Update',
    updating: 'Installing update...',
    changelogTitle: 'Changelog',
    ocrPreviewTitle: 'Recognized Text',
    ocrCopied: 'Text copied to clipboard (Ctrl+V)',
    ocrMissingRu:
      'Russian OCR language pack is not installed in Windows. You can add it in Windows Language Settings.',
    openWinLangSettings: 'Windows Language Settings',
    copyText: 'Copy text',
    ocrEmpty: 'No text detected in the selected area.',
  },
};
