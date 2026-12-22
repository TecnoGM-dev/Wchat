; Aspecto y páginas propias del instalador de Wchat.
;
; Tres pantallas: opciones, avance y listo. La ventana mide 600x430 (a 96 ppp) y todo se coloca en píxeles según la
; escala de la pantalla. En silencio (/S, que usan las actualizaciones) y en modo pasivo (/P) no aparece ninguna.

!define ACCESO "${PRODUCTNAME}"
!define CLAVE_RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define CARPETA_FIJADOS "$APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"

!define ANCHO 600
!define ALTO 430
!define CABECERA 148
!define PIE 58
!define GRIS 0x5F6B6A
!define TINTA 0x1B2A28

Var Escala            ; ppp de la pantalla (96 = 100 %)
Var ImagenCabecera
Var FuenteTitulo
Var FuenteTexto
Var FuenteChica

; Lo que se eligió: 1 sí, 0 no, vacío = dejar como esté
Var QuiereEscritorio
Var QuiereAnclar
Var QuiereInicio

Var VersionPrevia     ; versión ya instalada, vacía si no hay
Var YaAnclada         ; 1 si ya está en la barra de tareas
Var InicioPrevio      ; valor actual del arranque con Windows
Var CasillaEscritorio
Var CasillaAnclar
Var CasillaInicio
Var Dialogo
Var Control
Var Texto
Var BuscaFijado
Var ArchivoFijado
Var EsNuestro
Var X
Var Y
Var AN
Var AL

; Convierte medidas de diseño (96 ppp) a píxeles de esta pantalla, en $X $Y $AN $AL
!macro Medidas x y an al
  IntOp $X ${x} * $Escala
  IntOp $X $X / 96
  IntOp $Y ${y} * $Escala
  IntOp $Y $Y / 96
  IntOp $AN ${an} * $Escala
  IntOp $AN $AN / 96
  IntOp $AL ${al} * $Escala
  IntOp $AL $AL / 96
!macroend
!define Medidas `!insertmacro Medidas`

!macro Colocar ventana x y an al
  ${Medidas} ${x} ${y} ${an} ${al}
  System::Call 'user32::SetWindowPos(p ${ventana}, p 0, i $X, i $Y, i $AN, i $AL, i 0x14)' ; sin cambiar orden ni activar
!macroend
!define Colocar `!insertmacro Colocar`

!macro Rotulo x y an al texto fuente color
  ${Medidas} ${x} ${y} ${an} ${al}
  ${NSD_CreateLabel} $X $Y $AN $AL "${texto}"
  Pop $Control
  SendMessage $Control ${WM_SETFONT} ${fuente} 0
  SetCtlColors $Control ${color} 0xFFFFFF
!macroend
!define Rotulo `!insertmacro Rotulo`

!macro Casilla y texto variable
  ${Medidas} 32 ${y} 536 24
  ${NSD_CreateCheckbox} $X $Y $AN $AL "${texto}"
  Pop ${variable}
  SendMessage ${variable} ${WM_SETFONT} $FuenteTexto 0
  SetCtlColors ${variable} ${TINTA} 0xFFFFFF
!macroend
!define Casilla `!insertmacro Casilla`

; ---------- ventana ----------

Function PielIniciar
  System::Call 'user32::GetDpiForWindow(p $HWNDPARENT) i .r0'
  StrCpy $Escala $0
  ${If} $Escala < 96
    StrCpy $Escala 96
  ${EndIf}

  CreateFont $FuenteTitulo "Segoe UI Semibold" 14 600
  CreateFont $FuenteTexto "Segoe UI" 10 400
  CreateFont $FuenteChica "Segoe UI" 9 400

  ; Tamaño del área útil: se suma lo que ocupan el título y los bordes, y se centra en la pantalla.
  System::Call '*(i 0, i 0, i 0, i 0) p .r1'
  System::Call 'user32::GetWindowRect(p $HWNDPARENT, p r1)'
  System::Call '*$1(i .r2, i .r3, i .r4, i .r5)'
  System::Call 'user32::GetClientRect(p $HWNDPARENT, p r1)'
  System::Call '*$1(i, i, i .r6, i .r7)'
  IntOp $8 $4 - $2
  IntOp $8 $8 - $6 ; bordes a lo ancho
  IntOp $9 $5 - $3
  IntOp $9 $9 - $7 ; título y bordes a lo alto
  ${Medidas} 0 0 ${ANCHO} ${ALTO}
  IntOp $8 $8 + $AN
  IntOp $9 $9 + $AL
  System::Call 'user32::SystemParametersInfoW(i 0x30, i 0, p r1, i 0)' ; área de trabajo
  System::Call '*$1(i .r2, i .r3, i .r4, i .r5)'
  System::Free $1
  IntOp $6 $2 + $4
  IntOp $6 $6 - $8
  IntOp $6 $6 / 2
  IntOp $7 $3 + $5
  IntOp $7 $7 - $9
  IntOp $7 $7 / 2
  System::Call 'user32::SetWindowPos(p $HWNDPARENT, p 0, i r6, i r7, i r8, i r9, i 0x14)'
  SetCtlColors $HWNDPARENT "" 0xFFFFFF

  ; Los adornos del asistente clásico no se usan (se sacan de la vista; algunos los vuelve a mostrar NSIS).
  !macro Esconder id
    GetDlgItem $Control $HWNDPARENT ${id}
    ShowWindow $Control ${SW_HIDE}
    System::Call 'user32::SetWindowPos(p $Control, p 0, i -5000, i -5000, i 0, i 0, i 0x15)'
  !macroend
  !insertmacro Esconder 3
  !insertmacro Esconder 1028
  !insertmacro Esconder 1256
  !insertmacro Esconder 1034
  !insertmacro Esconder 1035
  !insertmacro Esconder 1036
  !insertmacro Esconder 1037
  !insertmacro Esconder 1038
  !insertmacro Esconder 1039
  !insertmacro Esconder 1045
  !insertmacro Esconder 1046

  ; Cabecera: la imagen hecha para esta escala, o la siguiente más grande.
  InitPluginsDir
  ${If} $Escala <= 96
    File "/oname=$PLUGINSDIR\cabecera.bmp" "${TAURIDIR}\instalador\img\cabecera-100.bmp"
  ${ElseIf} $Escala <= 120
    File "/oname=$PLUGINSDIR\cabecera.bmp" "${TAURIDIR}\instalador\img\cabecera-125.bmp"
  ${ElseIf} $Escala <= 144
    File "/oname=$PLUGINSDIR\cabecera.bmp" "${TAURIDIR}\instalador\img\cabecera-150.bmp"
  ${ElseIf} $Escala <= 168
    File "/oname=$PLUGINSDIR\cabecera.bmp" "${TAURIDIR}\instalador\img\cabecera-175.bmp"
  ${Else}
    File "/oname=$PLUGINSDIR\cabecera.bmp" "${TAURIDIR}\instalador\img\cabecera-200.bmp"
  ${EndIf}
  ${Medidas} 0 0 ${ANCHO} ${CABECERA}
  System::Call 'user32::LoadImageW(p 0, w "$PLUGINSDIR\cabecera.bmp", i 0, i $AN, i $AL, i 0x10) p .r0'
  StrCpy $ImagenCabecera $0
  ; WS_CHILD | WS_VISIBLE | SS_BITMAP
  System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i 0x5000000E, i 0, i 0, i $AN, i $AL, p $HWNDPARENT, p 0, p 0, p 0) p .r0'
  SendMessage $0 0x0172 0 $ImagenCabecera ; STM_SETIMAGE

  ; Línea sobre los botones: WS_CHILD | WS_VISIBLE | SS_LEFT
  IntOp $1 ${ALTO} - ${PIE}
  ${Medidas} 0 $1 ${ANCHO} 1
  System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i 0x50000000, i 0, i $Y, i $AN, i 1, p $HWNDPARENT, p 0, p 0, p 0) p .r0'
  SetCtlColors $0 "" 0xDDE5E3

  GetDlgItem $Control $HWNDPARENT 1
  ${Colocar} $Control 420 385 156 32
  SendMessage $Control ${WM_SETFONT} $FuenteTexto 1
  GetDlgItem $Control $HWNDPARENT 2
  ${Colocar} $Control 312 385 100 32
  SendMessage $Control ${WM_SETFONT} $FuenteTexto 1

  ; Aquí se colocan las páginas (nsDialogs toma la posición y el tamaño de este control).
  GetDlgItem $Control $HWNDPARENT 1018
  ${Colocar} $Control 0 ${CABECERA} ${ANCHO} 222
FunctionEnd

; ---------- qué hay ahora ----------

; Busca entre los accesos anclados a la barra uno que abra esta app.
Function BuscarAnclada
  StrCpy $YaAnclada 0
  FindFirst $BuscaFijado $ArchivoFijado "${CARPETA_FIJADOS}\*.lnk"
  ${DoWhile} $ArchivoFijado != ""
    !insertmacro IsShortcutTarget "${CARPETA_FIJADOS}\$ArchivoFijado" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $EsNuestro
    ${If} $EsNuestro = 1
      StrCpy $YaAnclada 1
      ${ExitDo}
    ${EndIf}
    FindNext $BuscaFijado $ArchivoFijado
  ${Loop}
  FindClose $BuscaFijado
FunctionEnd

; ---------- 1. opciones ----------

Function PaginaOpciones
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}

  StrCpy $VersionPrevia ""
  ${If} ${FileExists} "$INSTDIR\uninstall.exe"
    ReadRegStr $VersionPrevia SHCTX "${UNINSTKEY}" "DisplayVersion"
  ${EndIf}
  Call BuscarAnclada
  ReadRegStr $InicioPrevio HKCU "${CLAVE_RUN}" "${ACCESO}"

  nsDialogs::Create 1018
  Pop $Dialogo
  ${If} $Dialogo == error
    Abort
  ${EndIf}
  SetCtlColors $Dialogo "" 0xFFFFFF

  GetDlgItem $Control $HWNDPARENT 1
  ${If} $VersionPrevia == ""
    SendMessage $Control ${WM_SETTEXT} 0 "STR:Instalar"
    ${Rotulo} 32 18 536 28 "Instalar ${PRODUCTNAME} ${VERSION}" $FuenteTitulo ${TINTA}
    ${Rotulo} 32 47 536 22 "Al abrirla, vincula tu teléfono con el código QR." $FuenteChica ${GRIS}
  ${ElseIf} $VersionPrevia == "${VERSION}"
    SendMessage $Control ${WM_SETTEXT} 0 "STR:Reinstalar"
    ${Rotulo} 32 18 536 28 "Reinstalar ${PRODUCTNAME} ${VERSION}" $FuenteTitulo ${TINTA}
    ${Rotulo} 32 47 536 22 "Ya la tienes. Tus cuentas, chats y ajustes se conservan." $FuenteChica ${GRIS}
  ${Else}
    SendMessage $Control ${WM_SETTEXT} 0 "STR:Actualizar"
    ${Rotulo} 32 18 536 28 "Actualizar ${PRODUCTNAME} a la ${VERSION}" $FuenteTitulo ${TINTA}
    ${Rotulo} 32 47 536 22 "Tienes la $VersionPrevia. Tus cuentas, chats y ajustes se conservan." $FuenteChica ${GRIS}
  ${EndIf}
  GetDlgItem $Control $HWNDPARENT 2
  SendMessage $Control ${WM_SETTEXT} 0 "STR:Cancelar"

  ${Casilla} 82 "Crear el icono en el escritorio" $CasillaEscritorio
  ${NSD_Check} $CasillaEscritorio

  ${If} $YaAnclada = 1
    ${Casilla} 111 "Ya está anclada a la barra de tareas" $CasillaAnclar
    EnableWindow $CasillaAnclar 0
  ${Else}
    ${Casilla} 111 "Anclar a la barra de tareas (Windows te pedirá confirmarlo)" $CasillaAnclar
  ${EndIf}
  ${NSD_Check} $CasillaAnclar

  ${Casilla} 140 "Abrir al iniciar Windows, junto al reloj" $CasillaInicio
  ; Se marca en una instalación nueva; si ya estaba instalada, se respeta lo que tenga.
  ${If} $VersionPrevia == ""
  ${OrIf} $InicioPrevio != ""
    ${NSD_Check} $CasillaInicio
  ${EndIf}

  ${Rotulo} 32 184 536 20 "Se instala solo para tu usuario, sin permisos de administrador." $FuenteChica ${GRIS}

  nsDialogs::Show
FunctionEnd

Function PaginaOpcionesSalir
  ${NSD_GetState} $CasillaEscritorio $QuiereEscritorio
  ${NSD_GetState} $CasillaInicio $QuiereInicio
  ${NSD_GetState} $CasillaAnclar $QuiereAnclar
  ${If} $YaAnclada = 1
    StrCpy $QuiereAnclar 0
  ${EndIf}
FunctionEnd

; ---------- 2. avance ----------

Function PaginaAvance
  FindWindow $Dialogo "#32770" "" $HWNDPARENT
  ${Colocar} $Dialogo 0 ${CABECERA} ${ANCHO} 222
  SetCtlColors $Dialogo "" 0xFFFFFF

  ${Medidas} 32 18 536 28
  System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "Instalando ${PRODUCTNAME}…", i 0x50000000, i $X, i $Y, i $AN, i $AL, p $Dialogo, p 0, p 0, p 0) p .r0'
  SendMessage $0 ${WM_SETFONT} $FuenteTitulo 1
  SetCtlColors $0 ${TINTA} 0xFFFFFF

  GetDlgItem $Control $Dialogo 1004 ; barra
  ${Colocar} $Control 32 68 536 10
  GetDlgItem $Control $Dialogo 1006 ; qué está haciendo
  ${Colocar} $Control 32 88 536 40
  SendMessage $Control ${WM_SETFONT} $FuenteChica 1
  SetCtlColors $Control ${GRIS} 0xFFFFFF
  GetDlgItem $Control $Dialogo 1027 ; ver detalles
  ShowWindow $Control ${SW_HIDE}
  GetDlgItem $Control $Dialogo 1016
  ShowWindow $Control ${SW_HIDE}

  GetDlgItem $Control $HWNDPARENT 1
  SendMessage $Control ${WM_SETTEXT} 0 "STR:Instalando…"
FunctionEnd

; ---------- 3. listo ----------

Function PaginaListo
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  nsDialogs::Create 1018
  Pop $Dialogo
  ${If} $Dialogo == error
    Abort
  ${EndIf}
  SetCtlColors $Dialogo "" 0xFFFFFF

  ${Rotulo} 32 18 536 28 "Listo, ya quedó instalada" $FuenteTitulo ${TINTA}

  StrCpy $Texto "✓  En el menú Inicio"
  ${If} $QuiereEscritorio = 1
    StrCpy $Texto "$Texto$\r$\n✓  Con icono en el escritorio"
  ${EndIf}
  ${If} $QuiereInicio = 1
    StrCpy $Texto "$Texto$\r$\n✓  Se abre al iniciar Windows"
  ${EndIf}
  ${If} $YaAnclada = 1
    StrCpy $Texto "$Texto$\r$\n✓  Anclada a la barra de tareas"
  ${EndIf}
  ${Rotulo} 32 58 536 88 "$Texto" $FuenteTexto ${TINTA}

  ${If} $QuiereAnclar = 1
    ${Rotulo} 32 160 536 42 "Falta un paso: al abrirla, Windows te preguntará si quieres anclarla a la barra de tareas. Responde que sí." $FuenteTexto 0x007A67
  ${EndIf}

  GetDlgItem $Control $HWNDPARENT 1
  SendMessage $Control ${WM_SETTEXT} 0 "STR:Abrir ${PRODUCTNAME}"
  EnableWindow $Control 1
  GetDlgItem $Control $HWNDPARENT 2
  SendMessage $Control ${WM_SETTEXT} 0 "STR:Cerrar"
  EnableWindow $Control 1
  ShowWindow $Control ${SW_SHOW}
  ; NSIS desactiva la X al terminar; aquí cerrar es válido. SC_CLOSE, MF_BYCOMMAND | MF_ENABLED
  System::Call 'user32::GetSystemMenu(p $HWNDPARENT, i 0) p .r0'
  System::Call 'user32::EnableMenuItem(p r0, i 0xF060, i 0)'

  nsDialogs::Show
FunctionEnd

Function PaginaListoSalir
  ; La app debe quedar al frente: Windows solo deja pedir el anclado a la ventana activa.
  System::Call 'user32::AllowSetForegroundWindow(i -1)'
  ${If} $QuiereAnclar = 1
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "--anclar"
  ${Else}
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
  ${EndIf}
  Pop $0
FunctionEnd

; ---------- accesos ----------

; Un acceso que ya existe y es nuestro: se le pone la identidad de la app (la necesita para anclarse).
!macro RepasarAcceso ruta
  ${If} ${FileExists} "${ruta}"
    !insertmacro IsShortcutTarget "${ruta}" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $EsNuestro
    ${If} $EsNuestro = 1
      !insertmacro SetLnkAppUserModelId "${ruta}"
    ${EndIf}
  ${EndIf}
!macroend

!macro CrearAcceso ruta
  CreateShortcut "${ruta}" "$INSTDIR\${MAINBINARYNAME}.exe" "" "$INSTDIR\${MAINBINARYNAME}.exe" 0 SW_SHOWNORMAL "" "${ACCESO}"
  !insertmacro SetLnkAppUserModelId "${ruta}"
!macroend

; Solo se borra un acceso si abre esta app (nunca los de otras apps).
!macro BorrarAcceso ruta
  ${If} ${FileExists} "${ruta}"
    !insertmacro IsShortcutTarget "${ruta}" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $EsNuestro
    ${If} $EsNuestro = 1
      Delete "${ruta}"
    ${EndIf}
  ${EndIf}
!macroend

; Avisa al Explorador para que muestre los iconos nuevos enseguida (SHCNE_ASSOCCHANGED).
Function RefrescarIconos
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
FunctionEnd

Function PonerAccesos
  ; Al actualizar no se crea nada: quien quitó un icono no lo quiere de vuelta.
  ${If} $UpdateMode = 1
  ${OrIf} $NoShortcutMode = 1
    !insertmacro RepasarAcceso "$SMPROGRAMS\${ACCESO}.lnk"
    !insertmacro RepasarAcceso "$DESKTOP\${ACCESO}.lnk"
    Call RefrescarIconos
    Return
  ${EndIf}

  !insertmacro CrearAcceso "$SMPROGRAMS\${ACCESO}.lnk"

  ${If} $QuiereEscritorio = 1
    !insertmacro CrearAcceso "$DESKTOP\${ACCESO}.lnk"
  ${Else}
    !insertmacro BorrarAcceso "$DESKTOP\${ACCESO}.lnk"
  ${EndIf}

  ${If} $QuiereInicio == 1
    WriteRegStr HKCU "${CLAVE_RUN}" "${ACCESO}" '"$INSTDIR\${MAINBINARYNAME}.exe" --oculto'
  ${ElseIf} $QuiereInicio == 0
    DeleteRegValue HKCU "${CLAVE_RUN}" "${ACCESO}"
  ${EndIf}

  Call RefrescarIconos
FunctionEnd
