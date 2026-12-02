!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr HKCU "Software\Classes\*\shell\KITflow" "" "Обработать в KITflow"
  WriteRegStr HKCU "Software\Classes\*\shell\KITflow" "Icon" "$INSTDIR\KITflow.exe,0"
  WriteRegStr HKCU "Software\Classes\*\shell\KITflow\command" "" '"$INSTDIR\KITflow.exe" "%1"'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "Software\Classes\*\shell\KITflow"
!macroend
