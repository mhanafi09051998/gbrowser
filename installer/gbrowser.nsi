Unicode True

!include "MUI2.nsh"
!include "FileFunc.nsh"
!insertmacro GetParameters
!insertmacro GetOptions

!ifndef APP_VERSION
  !define APP_VERSION "2.0.0"
!endif

!define APP_NAME "GBrowser"
!define APP_PUBLISHER "Muhammad Hanafi"
!define APP_URL "https://github.com/mhanafi09051998/gbrowser"
!define APP_EXE "gbrowser.exe"
!define UNINSTALL_REG_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\GBrowser"
!define WEBVIEW2_GUID "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "..\dist\GBrowser-Setup-${APP_VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\GBrowser"
InstallDirRegKey HKCU "Software\GBrowser" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "FileDescription" "${APP_NAME} Windows 10/11 Standalone Installer"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 ${APP_PUBLISHER} (MIT)"

!define MUI_ABORTWARNING
!define MUI_ICON "..\assets\gbrowser.ico"
!define MUI_UNICON "..\assets\gbrowser.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Function EnsureWebView2
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_GUID}" "pv"
  ${If} $0 != ""
    Return
  ${EndIf}
  ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_GUID}" "pv"
  ${If} $0 != ""
    Return
  ${EndIf}
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_GUID}" "pv"
  ${If} $0 != ""
    Return
  ${EndIf}

  DetailPrint "Microsoft Edge WebView2 Runtime not found. Downloading Evergreen Bootstrapper..."
  nsExec::ExecToLog 'powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri ''https://go.microsoft.com/fwlink/p/?LinkId=2124703'' -OutFile ''$TEMP\MicrosoftEdgeWebview2Setup.exe'' -UseBasicParsing"'
  Pop $1
  ${If} $1 == 0
    DetailPrint "Installing Microsoft Edge WebView2 Runtime..."
    ExecWait '"$TEMP\MicrosoftEdgeWebview2Setup.exe" /silent /install'
    Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
  ${EndIf}
FunctionEnd

; Silent installs are launched by the in-app updater: relaunch the app ourselves
; unless /NORELAUNCH was passed (update applied on user-initiated exit).
Function .onInstSuccess
  IfSilent 0 +5
    ${GetParameters} $R0
    ClearErrors
    ${GetOptions} $R0 "/NORELAUNCH" $R1
    IfErrors 0 +2
      Exec '"$INSTDIR\${APP_EXE}"'
FunctionEnd

Section "GBrowser" SecMain
  SectionIn RO

  IfSilent 0 +2
    Sleep 1200
  nsExec::ExecToLog 'taskkill /F /IM ${APP_EXE}'
  Call EnsureWebView2

  SetOutPath "$INSTDIR"
  File "..\target\release\${APP_EXE}"
  File "..\assets\gbrowser.ico"
  File "..\LICENSE"
  File "..\README.md"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateShortCut "$SMPROGRAMS\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\gbrowser.ico" 0
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\gbrowser.ico" 0

  WriteRegStr HKCU "Software\GBrowser" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayIcon" "$INSTDIR\gbrowser.ico"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoRepair" 1

  ; Windows Default Browser & file-type registration (per-user HKCU)
  WriteRegStr HKCU "Software\Classes\GBrowserURL" "" "GBrowser URL"
  WriteRegStr HKCU "Software\Classes\GBrowserURL" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\GBrowserURL\DefaultIcon" "" "$INSTDIR\gbrowser.ico,0"
  WriteRegStr HKCU "Software\Classes\GBrowserURL\shell\open\command" "" '"$INSTDIR\${APP_EXE}" "%1"'

  WriteRegStr HKCU "Software\Classes\GBrowserHTML" "" "GBrowser Document"
  WriteRegStr HKCU "Software\Classes\GBrowserHTML\DefaultIcon" "" "$INSTDIR\gbrowser.ico,0"
  WriteRegStr HKCU "Software\Classes\GBrowserHTML\shell\open\command" "" '"$INSTDIR\${APP_EXE}" "%1"'

  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser" "" "${APP_NAME}"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\DefaultIcon" "" "$INSTDIR\gbrowser.ico,0"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\shell\open\command" "" '"$INSTDIR\${APP_EXE}"'
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities" "ApplicationName" "${APP_NAME}"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities" "ApplicationDescription" "Lightweight privacy web browser"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities" "ApplicationIcon" "$INSTDIR\gbrowser.ico,0"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities\URLAssociations" "http" "GBrowserURL"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities\URLAssociations" "https" "GBrowserURL"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities\FileAssociations" ".html" "GBrowserHTML"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities\FileAssociations" ".htm" "GBrowserHTML"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities\FileAssociations" ".pdf" "GBrowserHTML"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities\FileAssociations" ".svg" "GBrowserHTML"
  WriteRegStr HKCU "Software\Clients\StartMenuInternet\GBrowser\Capabilities\FileAssociations" ".webp" "GBrowserHTML"
  WriteRegStr HKCU "Software\RegisteredApplications" "GBrowser" "Software\Clients\StartMenuInternet\GBrowser\Capabilities"

  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "EstimatedSize" "$0"
SectionEnd

Section "Uninstall"
  nsExec::ExecToLog 'taskkill /F /IM ${APP_EXE}'

  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\gbrowser.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\${APP_NAME}.lnk"
  Delete "$DESKTOP\${APP_NAME}.lnk"

  DeleteRegKey HKCU "${UNINSTALL_REG_KEY}"
  DeleteRegKey HKCU "Software\GBrowser"
  DeleteRegKey HKCU "Software\Clients\StartMenuInternet\GBrowser"
  DeleteRegKey HKCU "Software\Classes\GBrowserURL"
  DeleteRegKey HKCU "Software\Classes\GBrowserHTML"
  DeleteRegValue HKCU "Software\RegisteredApplications" "GBrowser"
SectionEnd
