; Extra steps for the installer. An installer can't be bigger than 2 GB, so the files for NVIDIA cards
; are in a folder beside it (scripts/build_release.py). Without that folder, Listen uses the processor.
!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "$EXEDIR\NVIDIA\*.*"
    DetailPrint "Copying the files for NVIDIA cards"
    ClearErrors
    CopyFiles /SILENT "$EXEDIR\NVIDIA\*.*" "$INSTDIR\speech"
    ${If} ${Errors}
      DetailPrint "They could not be copied. Listen will use the processor."
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1 ; an update keeps them
    RMDir /r "$INSTDIR\speech"
    RMDir "$INSTDIR"
  ${EndIf}
!macroend
