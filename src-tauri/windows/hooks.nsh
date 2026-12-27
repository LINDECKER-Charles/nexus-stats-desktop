; Only one version may be installed. The wizard replaces the former one by default, but lets the
; user keep it and choose another folder, and asks nothing in silent mode.
!macro NSIS_HOOK_PREINSTALL
  Call GetPreviousInstallLocation
  ${If} $PreviousInstallDir != ""
  ${AndIf} $PreviousInstallDir != $INSTDIR
    ; Before its uninstaller, which would forget it even when it cannot be erased: the next attempt
    ; would then not know of it.
    !insertmacro CheckIfAppIsRunning "$PreviousInstallDir\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    Delete "$PreviousInstallDir\${MAINBINARYNAME}.exe"
    ${If} ${FileExists} "$PreviousInstallDir\${MAINBINARYNAME}.exe"
      !insertmacro RefuseSecondVersion
    ${EndIf}
    ExecWait '"$PreviousInstallDir\uninstall.exe" /S _?=$PreviousInstallDir' $UninstallExitCode
    ; Run in place, the uninstaller could not delete itself.
    Delete "$PreviousInstallDir\uninstall.exe"
    RMDir "$PreviousInstallDir"
  ${EndIf}

  ; Up to 0.2.1, an .msi was published too. It is installed for every user: Windows asks to confirm.
  Call FindWixInstall
  ${If} $WixSearchResult != ""
    ExecWait '"$SYSDIR\msiexec.exe" /x $WixSearchKey /passive' $UninstallExitCode
    Call FindWixInstall
    ${If} $WixSearchResult != ""
      !insertmacro RefuseSecondVersion
    ${EndIf}
  ${EndIf}
!macroend

!macro RefuseSecondVersion
  ${IfNot} ${Silent}
    MessageBox MB_ICONEXCLAMATION "$(unableToUninstall)"
  ${EndIf}
  SetErrorLevel 2
  Abort "$(unableToUninstall)"
!macroend
