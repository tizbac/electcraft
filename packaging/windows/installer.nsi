; ElectCraft Windows installer (NSIS, per-user install)
Unicode true
!include "MUI2.nsh"

!ifndef VERSION
!define VERSION "0.0.0"
!endif
!ifndef SRCDIR
!define SRCDIR "."
!endif
!ifndef OUTFILE
!define OUTFILE "electcraft-setup.exe"
!endif
!ifdef ICON
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!endif

!define APP_NAME "ElectCraft"
Name "${APP_NAME} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\ElectCraft"
InstallDirRegKey HKCU "Software\ElectCraft" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUninstDetails show

!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "English"

Section "ElectCraft" SEC_APP
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${SRCDIR}\electcraft.exe"
  File "${SRCDIR}\electcraft-cli.exe"
  File "${SRCDIR}\README.md"
  File "${SRCDIR}\LICENSE"
  SetOutPath "$INSTDIR\examples"
  File /r "${SRCDIR}\examples\*.ecsch"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  WriteRegStr HKCU "Software\ElectCraft" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ElectCraft" "DisplayName" "ElectCraft ${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ElectCraft" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ElectCraft" "Publisher" "Tiziano Bacocco"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ElectCraft" "DisplayIcon" "$INSTDIR\electcraft.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ElectCraft" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ElectCraft" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ElectCraft" "NoRepair" 1

  CreateDirectory "$SMPROGRAMS\ElectCraft"
  CreateShortcut "$SMPROGRAMS\ElectCraft\ElectCraft.lnk" "$INSTDIR\electcraft.exe"
  CreateShortcut "$SMPROGRAMS\ElectCraft\Disinstalla ElectCraft.lnk" "$INSTDIR\uninstall.exe"
  CreateShortcut "$DESKTOP\ElectCraft.lnk" "$INSTDIR\electcraft.exe"

  ; Associate .ecsch projects with ElectCraft (per-user).
  WriteRegStr HKCU "Software\Classes\.ecsch" "" "ElectCraft.Project"
  WriteRegStr HKCU "Software\Classes\ElectCraft.Project" "" "Progetto ElectCraft"
  WriteRegStr HKCU "Software\Classes\ElectCraft.Project\DefaultIcon" "" "$INSTDIR\electcraft.exe,0"
  WriteRegStr HKCU "Software\Classes\ElectCraft.Project\shell\open\command" "" '"$INSTDIR\electcraft.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\Applications\electcraft.exe\SupportedTypes" ".ecsch" ""
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\ElectCraft.lnk"
  Delete "$SMPROGRAMS\ElectCraft\ElectCraft.lnk"
  Delete "$SMPROGRAMS\ElectCraft\Disinstalla ElectCraft.lnk"
  RMDir "$SMPROGRAMS\ElectCraft"
  RMDir /r "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ElectCraft"
  DeleteRegKey HKCU "Software\ElectCraft"
  DeleteRegKey HKCU "Software\Classes\ElectCraft.Project"
  DeleteRegKey HKCU "Software\Classes\Applications\electcraft.exe"
  ReadRegStr $0 HKCU "Software\Classes\.ecsch" ""
  StrCmp $0 "ElectCraft.Project" 0 +2
    DeleteRegKey HKCU "Software\Classes\.ecsch"
SectionEnd
