; The Windows installer, for the current user: no administrator needed.
; Built by windows.sh, which passes VERSION, PROGRAM, ICON and
; OUT.
Unicode true
!include MUI2.nsh
!include LogicLib.nsh

Name "Gesit"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\Gesit"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "Gesit"
VIAddVersionKey FileDescription "Gesit installer"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey LegalCopyright "MIT"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\Gesit"
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Open Gesit"
!define MUI_FINISHPAGE_RUN_FUNCTION OpenGesit
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function OpenGesit
    ; The console host without a window, as the shortcut does (src/setup.rs).
    Exec '"$SYSDIR\conhost.exe" --headless "$INSTDIR\gesit.exe" launch'
FunctionEnd

; A Gesit that is running keeps its own file locked.
!macro StopGesit
    ${If} ${FileExists} "$INSTDIR\gesit.exe"
        nsExec::Exec '"$INSTDIR\gesit.exe" quit'
        Pop $0
        Sleep 1500
    ${EndIf}
!macroend

Section
    !insertmacro StopGesit
    ; The browser companion of Gesit 0.6 and before is gone.
    RMDir /r "$INSTDIR\companion"
    SetOutPath "$INSTDIR"
    File "/oname=gesit.exe" "${PROGRAM}"
    WriteUninstaller "$INSTDIR\uninstall.exe"
    CreateShortcut "$SMPROGRAMS\Gesit.lnk" "$SYSDIR\conhost.exe" '--headless "$INSTDIR\gesit.exe" launch' "$INSTDIR\gesit.exe" 0 SW_SHOWMINIMIZED
    WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Gesit"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL}" "Publisher" "Azvya Erstevan"
    WriteRegStr HKCU "${UNINSTALL}" "URLInfoAbout" "https://gesit.azvya.dev"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\gesit.exe"
    WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
    WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
SectionEnd

; Settings and memory are the user's and stay.
Section Uninstall
    !insertmacro StopGesit
    Delete "$SMPROGRAMS\Gesit.lnk"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Gesit"
    DeleteRegKey HKCU "${UNINSTALL}"
    RMDir /r "$INSTDIR\companion"
    Delete "$INSTDIR\gesit.exe"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"
SectionEnd
