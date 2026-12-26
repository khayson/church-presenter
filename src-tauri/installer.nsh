; Extra steps for the installer. It carries the files for NVIDIA cards (the large, accurate speech model) packed in one file of
; their own, made by scripts/build_release.py, and unpacks them only on a computer with such a card. Everywhere else, and when
; they can't be unpacked, Listen uses the processor and the small models, which are always installed.
!define NVIDIA_FILES "${__FILEDIR__}\target\nvidia.exe"

!macro NSIS_HOOK_POSTINSTALL
!if /FileExists "${NVIDIA_FILES}"
  ; NVIDIA's driver puts this file in Windows. Sysnative: this installer is a 32-bit program, and would be shown another folder.
  ${If} ${FileExists} "$WINDIR\Sysnative\nvcuda.dll"
    DetailPrint "NVIDIA card found: adding the accurate speech model. This takes a minute or two."
    InitPluginsDir
    File "/oname=$PLUGINSDIR\nvidia.exe" "${NVIDIA_FILES}"
    ExecWait '"$PLUGINSDIR\nvidia.exe" /S /D=$INSTDIR\speech' $0
    Delete "$PLUGINSDIR\nvidia.exe"
    ${If} $0 != 0 ; also when it could not start
      Delete "$INSTDIR\speech\whisper.bin" ; half a model is worse than none
      DetailPrint "It could not be added. Listen will use the processor."
    ${EndIf}
  ${Else}
    DetailPrint "No NVIDIA card: Listen will use the processor."
  ${EndIf}
!endif
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1 ; an update keeps them
    RMDir /r "$INSTDIR\speech"
    RMDir "$INSTDIR"
  ${EndIf}
!macroend
