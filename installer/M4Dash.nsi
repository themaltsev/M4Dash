Unicode true
RequestExecutionLevel highest
ManifestDPIAware true

!include "MUI2.nsh"
!include "LogicLib.nsh"

!ifndef APP_VERSION
  !define APP_VERSION "0.1.44"
!endif
!define APP_NAME "M4Dash"
!define APP_EXE "M4Dash.exe"
!define APP_STAGE "artifacts\M4Dash-Portable-v${APP_VERSION}-x64"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\M4PCMonitor"
!define MUI_ICON "assets\M4Dash.ico"
!define MUI_UNICON "assets\M4Dash.ico"
LangString DesktopShortcutSection 1033 "Create a desktop shortcut"
LangString DesktopShortcutSection 1049 "Создать ярлык на рабочем столе"
LangString DesktopShortcutDescription 1033 "Add or remove the M4Dash shortcut on the desktop."
LangString DesktopShortcutDescription 1049 "Добавить или убрать ярлык M4Dash на рабочем столе."

Name "${APP_NAME} ${APP_VERSION}"
OutFile "artifacts\M4Dash-Setup-${APP_VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\M4Dash"
InstallDirRegKey HKCU "Software\M4PCMonitor" "InstallDir"
ShowInstDetails show
ShowUnInstDetails show

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Запустить M4Dash"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

Var PreviousInstallDir
Var LegacyInstallDir
Function .onInit
  StrCpy $PreviousInstallDir $INSTDIR
  StrCpy $LegacyInstallDir "$LOCALAPPDATA\Programs\M4 PC Monitor"
  StrCmp $INSTDIR "$LegacyInstallDir" 0 init_done
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\M4Dash"
init_done:
FunctionEnd
Function un.onInit
  StrCpy $LegacyInstallDir "$LOCALAPPDATA\Programs\M4 PC Monitor"
FunctionEnd

!define WEBVIEW2_CLIENT "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!define WEBVIEW2_DOWNLOAD "https://go.microsoft.com/fwlink/p/?LinkId=2124703"

Function EnsureWebView2
  ; EdgeUpdate registration: machine-wide or current-user Evergreen Runtime.
  ReadRegStr $0 HKLM "SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\${WEBVIEW2_CLIENT}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\${WEBVIEW2_CLIENT}" "pv"
  ${EndIf}
  ${If} $0 == ""
    SetRegView 32
    ReadRegStr $0 HKLM "SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\${WEBVIEW2_CLIENT}" "pv"
    ${If} $0 == ""
      ReadRegStr $0 HKCU "SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\${WEBVIEW2_CLIENT}" "pv"
    ${EndIf}
    SetRegView 64
  ${EndIf}
  ${If} $0 != ""
  ${AndIf} $0 != "0.0.0.0"
    DetailPrint "WebView2 Runtime already installed: $0"
    Return
  ${EndIf}

  MessageBox MB_ICONQUESTION|MB_YESNO "Для работы интерфейса M4Dash требуется Microsoft Edge WebView2 Runtime.$\r$\nУстановить его сейчас с сайта Microsoft?" IDYES webview_install
  Abort "WebView2 Runtime is required to run M4Dash."
webview_install:
  DetailPrint "Downloading official Microsoft WebView2 Runtime installer..."
  InitPluginsDir
  File /oname=$PLUGINSDIR\\download-webview2.ps1 "scripts\\download-webview2.ps1"
  ExecWait '"$SYSDIR\\WindowsPowerShell\\v1.0\\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\\download-webview2.ps1" -Destination "$PLUGINSDIR\\MicrosoftEdgeWebview2Setup.exe"' $1
  ${If} $1 != 0
    MessageBox MB_ICONSTOP "Не удалось загрузить WebView2 Runtime. Код ошибки: $1. Проверьте подключение к интернету."
    Abort "WebView2 download failed"
  ${EndIf}
  ExecWait '"$PLUGINSDIR\\MicrosoftEdgeWebview2Setup.exe" /silent /install' $1
  ${If} $1 != 0
    MessageBox MB_ICONSTOP "Установка WebView2 Runtime завершилась с кодом $1."
    Abort "WebView2 installation failed"
  ${EndIf}
  DetailPrint "Microsoft WebView2 Runtime installed."
FunctionEnd

Section "M4Dash" SEC_MAIN
  SectionIn RO
  Call EnsureWebView2
  DetailPrint "Closing running M4Dash processes before replacing application files."
  ExecWait '"$SYSDIR\taskkill.exe" /F /T /IM M4Dash.exe'
  ExecWait '"$SYSDIR\taskkill.exe" /F /T /IM M4PCMonitor.exe'
  Sleep 1000
  ; Stop orphaned PowerShell sensor providers that can keep LibreHardwareMonitorLib.dll locked.
  InitPluginsDir
  File /oname=$PLUGINSDIR\\stop-sensor-provider.ps1 "scripts\\stop-sensor-provider.ps1"
  nsExec::ExecToLog '"$SYSDIR\\WindowsPowerShell\\v1.0\\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\\stop-sensor-provider.ps1"'
  Pop $0
  Sleep 1000
  ${If} ${FileExists} "$LegacyInstallDir\settings.json"
    ${IfNot} ${FileExists} "$INSTDIR\settings.json"
      CopyFiles /SILENT "$LegacyInstallDir\settings.json" "$INSTDIR\settings.json"
    ${EndIf}
  ${EndIf}
  ${If} ${FileExists} "$PreviousInstallDir\settings.json"
    ${IfNot} ${FileExists} "$INSTDIR\settings.json"
      CopyFiles /SILENT "$PreviousInstallDir\settings.json" "$INSTDIR\settings.json"
    ${EndIf}
  ${EndIf}
  CreateDirectory "$INSTDIR\fonts"
  ${If} ${FileExists} "$LegacyInstallDir\fonts\*.*"
    CopyFiles /SILENT "$LegacyInstallDir\fonts\*.*" "$INSTDIR\fonts"
  ${EndIf}
  ${If} $PreviousInstallDir != $INSTDIR
    ${If} ${FileExists} "$PreviousInstallDir\fonts\*.*"
      CopyFiles /SILENT "$PreviousInstallDir\fonts\*.*" "$INSTDIR\fonts"
    ${EndIf}
  ${EndIf}
  SetOutPath "$INSTDIR"
  File "${APP_STAGE}\M4Dash.exe"
  File "${APP_STAGE}\WebView2Loader.dll"
  File "${APP_STAGE}\M4Dash.ico"
  File "${APP_STAGE}\hardware-sensors.ps1"
  File "${APP_STAGE}\LibreHardwareMonitorLib.dll"
  File "${APP_STAGE}\LICENSE-LibreHardwareMonitor.txt"
  File "${APP_STAGE}\README_Portable.md"
  SetOutPath "$INSTDIR\assets\dist"
  File /r "${APP_STAGE}\assets\dist\*.*"
  ${If} ${FileExists} "$PreviousInstallDir\M4PCMonitor.exe"
    CopyFiles /SILENT "$INSTDIR\M4Dash.exe" "$PreviousInstallDir\M4PCMonitor.exe"
    SetFileAttributes "$PreviousInstallDir\M4PCMonitor.exe" HIDDEN
    ${If} $PreviousInstallDir != $INSTDIR
      SetFileAttributes "$PreviousInstallDir" HIDDEN
    ${EndIf}
  ${EndIf}
  ${If} $LegacyInstallDir != $PreviousInstallDir
    ${If} ${FileExists} "$LegacyInstallDir\M4PCMonitor.exe"
      CopyFiles /SILENT "$INSTDIR\M4Dash.exe" "$LegacyInstallDir\M4PCMonitor.exe"
      SetFileAttributes "$LegacyInstallDir\M4PCMonitor.exe" HIDDEN
      SetFileAttributes "$LegacyInstallDir" HIDDEN
    ${EndIf}
  ${EndIf}
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\M4Dash" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\M4PCMonitor" "InstallDir" "$INSTDIR"
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "M4PCMonitor"
  StrCmp $0 "" skip_autostart_migration
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "M4Dash" "$\"$INSTDIR\${APP_EXE}$\" --background"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "M4PCMonitor"
skip_autostart_migration:
  Delete "$DESKTOP\M4 PC Monitor.lnk"
  Delete "$DESKTOP\M4Dash.lnk"
  Delete "$SMPROGRAMS\M4 PC Monitor\M4 PC Monitor.lnk"
  RMDir "$SMPROGRAMS\M4 PC Monitor"
  CreateDirectory "$SMPROGRAMS\M4Dash"
  CreateShortcut "$SMPROGRAMS\M4Dash\M4Dash.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\M4Dash.ico"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\M4Dash.ico"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "M4"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "$(DesktopShortcutSection)" SEC_DESKTOP
  CreateShortcut "$DESKTOP\M4Dash.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\M4Dash.ico"
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_DESKTOP} "$(DesktopShortcutDescription)"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  Delete "$SMSTARTUP\M4 PC Monitor.lnk"
  Delete "$SMSTARTUP\M4Dash.lnk"
  Delete "$DESKTOP\M4 PC Monitor.lnk"
  Delete "$DESKTOP\M4Dash.lnk"
  Delete "$SMPROGRAMS\M4 PC Monitor\M4 PC Monitor.lnk"
  Delete "$SMPROGRAMS\M4Dash\M4Dash.lnk"
  RMDir "$SMPROGRAMS\M4 PC Monitor"
  RMDir "$SMPROGRAMS\M4Dash"
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\M4PCMonitor.exe"
  Delete "$INSTDIR\M4Dash.ico"
  Delete "$INSTDIR\M4PCMonitor.ico"
  Delete "$INSTDIR\hardware-sensors.ps1"
  Delete "$INSTDIR\LibreHardwareMonitorLib.dll"
  Delete "$INSTDIR\LICENSE-LibreHardwareMonitor.txt"
  Delete "$INSTDIR\README_Portable.md"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$INSTDIR\settings.json"
  RMDir /r "$INSTDIR\fonts"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "Software\M4Dash"
  DeleteRegKey HKCU "Software\M4PCMonitor"
  IfFileExists "$LegacyInstallDir\M4PCMonitor.exe" 0 +2
  RMDir /r "$LegacyInstallDir"
SectionEnd
