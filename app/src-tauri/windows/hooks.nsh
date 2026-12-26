; Added to the installer that Tauri makes. The quarantine and the history stay when PhUninstaller is
; uninstalled, and this says so if files are still in the quarantine.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    Push $R0
    Push $R1
    Push $R2
    ReadEnvStr $R0 PROGRAMDATA
    ; Each removal with files in the quarantine has a folder there.
    FindFirst $R1 $R2 "$R0\PhUninstaller\Quarantine\*"
    ${DoWhile} $R2 != ""
      ${If} $R2 != "."
      ${AndIf} $R2 != ".."
        FindClose $R1
        MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 "PhUninstaller still keeps files of apps that you removed. Without PhUninstaller you cannot put them back or delete them.$\r$\n$\r$\nThey stay on this computer, and you can use them again after you install PhUninstaller again.$\r$\n$\r$\nUninstall PhUninstaller now?" /SD IDYES IDYES phu_go_on
        Abort
      ${EndIf}
      FindNext $R1 $R2
    ${Loop}
    FindClose $R1
    phu_go_on:
    Pop $R2
    Pop $R1
    Pop $R0
  ${EndIf}
!macroend
