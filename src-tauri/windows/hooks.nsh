; Clean replace of a previous Athena NSIS install before copying new files.
; Preserves %APPDATA%\com.dragonzemp.athena (settings, lyrics cache, tokens).

Var AthenaSavedRunValue
Var AthenaPrevInstallDir

!macro NSIS_HOOK_PREINSTALL
  StrCpy $AthenaSavedRunValue ""
  StrCpy $AthenaPrevInstallDir ""

  ReadRegStr $AthenaSavedRunValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"

  ReadRegStr $AthenaPrevInstallDir SHCTX "${MANUPRODUCTKEY}" ""
  StrCmp $AthenaPrevInstallDir "" athena_hook_pre_done

  DetailPrint "Removing previous Athena installation..."
  ExecWait '$\"$WINDIR\System32\taskkill.exe$\" /F /IM ${MAINBINARYNAME}.exe /T' $0

  IfFileExists "$AthenaPrevInstallDir\uninstall.exe" 0 athena_hook_wipe_dir
  ExecWait '$\"$AthenaPrevInstallDir\uninstall.exe$\" /S _?=$AthenaPrevInstallDir' $1
  Delete "$AthenaPrevInstallDir\uninstall.exe"

  athena_hook_wipe_dir:
  Delete "$AthenaPrevInstallDir\${MAINBINARYNAME}.exe"
  Delete "$AthenaPrevInstallDir\uninstall.exe"
  RMDir /r "$AthenaPrevInstallDir"

  athena_hook_pre_done:
!macroend

!macro NSIS_HOOK_POSTINSTALL
  StrCmp $AthenaSavedRunValue "" athena_hook_post_done
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" $AthenaSavedRunValue
  athena_hook_post_done:
!macroend