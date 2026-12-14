Unicode true
RequestExecutionLevel user
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "x64.nsh"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbita"
!define LINK "$SMPROGRAMS\Órbita.lnk"

Name "Órbita"
OutFile "${SETUP}"
InstallDir "$LOCALAPPDATA\Programs\Orbita"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Órbita"
VIAddVersionKey "FileDescription" "Instalador do Órbita"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Órbita"
!define MUI_ICON "${LOGO}"
!define MUI_UNICON "${LOGO}"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Orbita.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "--mostrar"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "O Órbita requer o Windows de 64 bits." /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

Section "Órbita"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /oname=Orbita.exe "${PORTABLE}"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "${LINK}" "$INSTDIR\Orbita.exe" "--mostrar"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Órbita"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\Orbita.exe,0"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  ClearErrors
  Delete "$INSTDIR\Orbita.exe"
  IfErrors 0 +3
    MessageBox MB_ICONSTOP "Na bandeja, escolha Sair do Órbita e repita a desinstalação." /SD IDOK
    Abort
  Delete "${LINK}"
  DeleteRegKey HKCU "${KEY}"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
SectionEnd
