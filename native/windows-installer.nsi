Unicode true
Name "SoundPlayer Rust"
OutFile "target\SoundPlayer-Rust-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\SoundPlayer Rust"
RequestExecutionLevel user
SetCompressor /SOLID lzma
Icon "icons\icon.ico"
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\SoundPlayerRust"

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
  CreateShortcut "$SMPROGRAMS\SoundPlayer Rust.lnk" "$INSTDIR\SoundPlayer.exe"
  WriteRegStr HKCU "${APPKEY}" "DisplayName" "SoundPlayer Rust"
  WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "1.2.0"
  WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\SoundPlayer.exe"
  WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\SoundPlayer Rust.lnk"
  DeleteRegKey HKCU "${APPKEY}"
  Delete "$INSTDIR\SoundPlayer.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\licenses\JSZip.md"
  Delete "$INSTDIR\licenses\Material-Icons.txt"
  RMDir "$INSTDIR\licenses"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
