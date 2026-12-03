Unicode true
Name "SoundPlayer Rust Preview"
OutFile "target\SoundPlayer-Rust-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\SoundPlayer Rust Preview"
RequestExecutionLevel user
SetCompressor /SOLID lzma
Icon "icons\icon.ico"
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\SoundPlayerRustPreview"

Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "target\portable\SoundPlayer\SoundPlayer.exe"
  File "target\portable\SoundPlayer\LICENSE"
  SetOutPath "$INSTDIR\licenses"
  File "target\portable\SoundPlayer\licenses\JSZip.md"
  File "target\portable\SoundPlayer\licenses\Material-Icons.txt"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\SoundPlayer Rust Preview.lnk" "$INSTDIR\SoundPlayer.exe"
  WriteRegStr HKCU "${APPKEY}" "DisplayName" "SoundPlayer Rust Preview"
  WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\SoundPlayer.exe"
  WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\SoundPlayer Rust Preview.lnk"
  DeleteRegKey HKCU "${APPKEY}"
  Delete "$INSTDIR\SoundPlayer.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\licenses\JSZip.md"
  Delete "$INSTDIR\licenses\Material-Icons.txt"
  RMDir "$INSTDIR\licenses"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
