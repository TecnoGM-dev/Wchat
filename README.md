<p align="center">
  <img src="docs/img/banner.webp" alt="Wchat, cliente de escritorio para Windows" width="100%">
</p>

# Wchat

Cliente de escritorio no oficial para Windows: mensajes, llamadas, videollamadas, estados y canales, con **varias cuentas abiertas a la vez**. Wchat guarda tus chats solo en tu computadora, sin servidores propios.

Está hecho en Rust con [Tauri 2](https://tauri.app). La conexión y el cifrado los pone la librería [`whatsapp-rust`](https://github.com/oxidezap/whatsapp-rust).

<p align="center">
  <img src="docs/img/principal.webp" alt="Ventana principal: barra de cuentas a la izquierda, lista de chats y una conversación abierta" width="100%">
</p>

> **Aviso.** Es un proyecto independiente: no está afiliado a Meta ni avalado por ella. Usar un cliente no oficial puede ir contra las condiciones del servicio y causar la suspensión de tu cuenta.

Las personas, los números y los mensajes que salen en las fotos son inventados.

## Descargar

**[Descargar Wchat](https://github.com/TecnoGM-dev/Wchat/releases/latest)** para Windows 10 y 11 de 64 bits.

1. En esa página, baja el archivo que termina en `x64-setup.exe` y ábrelo.
2. El instalador no está firmado, así que Windows puede avisar que protegió tu equipo. Elige **Más información** y luego **Ejecutar de todas formas**.
3. Sigue los pasos. No pide permisos de administrador.

Para actualizar, baja el instalador nuevo y ábrelo. Se conservan tus cuentas, chats y ajustes.

## Rendimiento

Con **4 cuentas conectadas a la vez**, Wchat usó unas **10 veces menos memoria** que la app oficial de escritorio.

<p align="center">
  <img src="docs/img/rendimiento.webp" alt="Memoria en uso: Wchat con 4 cuentas conectadas, 41.2 MB; app oficial, 412.5 MB" width="100%">
</p>

| | Wchat, 4 cuentas | App oficial |
| --- | --- | --- |
| **Memoria** | 41.2 MB | 412.5 MB |
| **Procesos** | 7 | 10 |
| **Procesador** | 0.1% | 0.1% |
| **Disco** | 0 MB/s | 0.1 MB/s |
| **Red** | 0 Mbps | 0 Mbps |

Es una sola medición, con las dos apps al mismo tiempo en la misma computadora y casi sin actividad. Se hizo con la versión 1.0.7. El consumo cambia según tus chats y lo que estés haciendo.

## Contenido

- [Descargar](#descargar)
- [Rendimiento](#rendimiento)
- [Empezar: vincular tu teléfono](#empezar-vincular-tu-teléfono)
- [Varias cuentas](#varias-cuentas)
- [La barra y la lista de chats](#la-barra-y-la-lista-de-chats)
- [Dentro de un chat](#dentro-de-un-chat)
- [Opciones de un mensaje](#opciones-de-un-mensaje)
- [Formato, menciones, emojis y stickers](#formato-menciones-emojis-y-stickers)
- [Enviar archivos y encuestas](#enviar-archivos-y-encuestas)
- [Notas de voz](#notas-de-voz)
- [Mensajes rápidos](#mensajes-rápidos)
- [Información del contacto o del grupo](#información-del-contacto-o-del-grupo)
- [Estados](#estados)
- [Canales](#canales)
- [Llamadas y videollamadas](#llamadas-y-videollamadas)
- [Ver fotos y documentos](#ver-fotos-y-documentos)
- [Configuración](#configuración)
- [El icono junto al reloj](#el-icono-junto-al-reloj)
- [Atajos de teclado](#atajos-de-teclado)
- [Qué se guarda y dónde](#qué-se-guarda-y-dónde)
- [Lo que todavía no hace](#lo-que-todavía-no-hace)
- [Compilar en Windows](#compilar-en-windows)
- [Licencias de terceros](#licencias-de-terceros)

## Empezar: vincular tu teléfono

<p align="center">
  <img src="docs/img/vincular.webp" alt="Pantalla con las instrucciones y el código QR para vincular el teléfono" width="80%">
</p>

1. Abre Wchat. Aparece un código QR.
2. En tu teléfono, abre la app donde tienes tus chats y entra a **Menú (⋮)** o **Ajustes**, luego a **Dispositivos vinculados** y toca **Vincular un dispositivo**.
3. Escanea el código. Se renueva solo cada pocos segundos, así que no hay prisa.
4. Espera a que lleguen tus chats. Wchat le pide a tu teléfono hasta un año de historial.

| Botón | Qué hace |
| --- | --- |
| **Ver mensajes guardados** | Quita la pantalla del código y muestra lo que ya estaba guardado en este equipo. |

Para ver mensajes más viejos, sube hasta el inicio de un chat y Wchat se los pide a tu teléfono, que debe tener internet.

En la lista de dispositivos vinculados de tu teléfono, este equipo aparece con el nombre **rust**. Cada teléfono acepta hasta cuatro dispositivos.

## Varias cuentas

Puedes tener varias cuentas abiertas, por ejemplo la personal, la del trabajo y la de un negocio. Cada una tiene sus propios chats, su conexión y sus avisos. **Todas siguen recibiendo mensajes**, aunque solo veas una.

### Agregar una cuenta

<table>
  <tr>
    <td width="42%" valign="top"><img src="docs/img/cuenta-1.webp" alt="Paso 1: botón de más en la barra izquierda"></td>
    <td valign="top"><img src="docs/img/cuenta-2.webp" alt="Pasos 2 y 3: ventana Nueva cuenta con el nombre y el botón Crear y vincular"></td>
  </tr>
</table>

1. Haz clic en **＋** (*Agregar cuenta*), en la barra de la izquierda. También está en **Configuración**, con el botón **Agregar otra cuenta**.
2. Escribe un nombre para reconocerla, como *Trabajo*. Puede tener hasta 24 letras.
3. Haz clic en **Crear y vincular**. Aparece el código QR de esa cuenta.
4. Escanéalo con el teléfono que tiene **ese número**, igual que la primera vez.

Repite los pasos con cada cuenta que quieras agregar.

> ¿Todavía no quieres vincularla? Haz clic en **Ver mensajes guardados** y luego en el círculo de tu otra cuenta. La nueva se queda esperando su código.

### Cambiar de cuenta

<p align="center">
  <img src="docs/img/cuentas-circulos.webp" alt="Los círculos de las cuentas con sus señales explicadas" width="62%">
</p>

Cada cuenta es un círculo en la barra, con su foto o su inicial. Haz clic en uno para ver esa cuenta. Los colores te dicen cómo está:

| Señal | Qué significa |
| --- | --- |
| Aro alrededor | Es la cuenta que estás viendo. |
| Número | Mensajes sin leer en esa cuenta. |
| Punto verde | Está conectada. |
| Punto ámbar | Falta escanear su código QR. |
| Punto gris | Sin conexión por ahora. |

Si entra una llamada en otra cuenta, Wchat cambia a esa cuenta para que puedas contestar.

### Renombrar, cerrar sesión o eliminar una cuenta

<table>
  <tr>
    <td width="42%" valign="top"><img src="docs/img/cuentas.webp" alt="Menú que sale con clic derecho sobre una cuenta"></td>
    <td valign="top">

**Clic derecho sobre el círculo**

- **Abrir esta cuenta.** Cambia a esa cuenta.
- **Renombrar.** Cambia el nombre que ves en la barra.
- **Configurar cuenta.** Abre la configuración de esa cuenta.

</td>
  </tr>
</table>

En **Configuración**, hasta abajo, están los botones de la cuenta que estás viendo:

<p align="center">
  <img src="docs/img/cuenta-config.webp" alt="Sección Cuenta de la configuración" width="80%">
</p>

| Botón | Qué hace |
| --- | --- |
| **Renombrar este perfil** | Cambia el nombre de la cuenta en la barra. |
| **Agregar otra cuenta** | Hace lo mismo que el botón **＋**. |
| **Cerrar sesión de «…» en este equipo** | La desvincula de tu teléfono y muestra un código nuevo. Los chats guardados se quedan. Haz clic otra vez para confirmar. |
| **Eliminar este perfil** | La desvincula y borra de este equipo la cuenta con sus chats. Haz clic otra vez para confirmar. No aparece en la primera cuenta, que no se puede eliminar. |

Nada de esto borra tu cuenta ni los chats de tu teléfono.

## La barra y la lista de chats

<table>
  <tr>
    <td width="44%" valign="top"><img src="docs/img/barra.webp" alt="Barra izquierda y lista de chats con cada botón numerado"></td>
    <td valign="top">

**Barra de la izquierda**

1. **Chats.** Tus conversaciones.
2. **Estados.** Los de tus contactos y el tuyo.
3. **Canales.** Los que sigues.
4. **Llamadas.** Tu historial de llamadas.
5. **Configuración.** Colores, avisos, inicio con Windows y cuentas.
6. **Agregar cuenta.** Vincula otro número.
7. **Tus cuentas.** Clic para ver una; clic derecho para sus opciones.

**Lista de chats**

8. **Nuevo chat.** Elige un contacto o escribe un número. En *Estados*, este botón agrega un estado.
9. **Menú.** Nuevo grupo, archivados, destacados y más.
10. **Buscar.** Encuentra chats, contactos, mensajes y números. <kbd>Enter</kbd> abre el primer resultado.
11. **Filtros.** *Todos*, *No leídos*, *Grupos*, *Favoritos* (chats con mensajes destacados) y tus etiquetas. La fila se desliza hacia los lados.
12. **Archivados.** Los chats que sacaste de la lista.
13. **Foto.** Si tiene un aro, esa persona publicó un estado. Haz clic en la foto para verlo.
14. **Opciones del chat.** La flecha sale al pasar el mouse. También sirve el clic derecho.

Las palomitas de tus mensajes: ✓ enviado, ✓✓ entregado y ✓✓ en azul, leído.

</td>
  </tr>
</table>

### Los dos menús de la lista

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/img/menu-lista.webp" alt="Menú de tres puntos de la lista de chats"></td>
    <td width="50%" valign="top"><img src="docs/img/menu-fila.webp" alt="Menú de opciones de un chat"></td>
  </tr>
</table>

**Menú de la lista (⋮)**

| Opción | Qué hace |
| --- | --- |
| **Nuevo chat** | Abre tus contactos para elegir con quién hablar. |
| **Nuevo grupo** | Crea un grupo con los contactos que marques. |
| **Chats archivados** | Muestra los que archivaste. |
| **Mensajes destacados** | Reúne los mensajes que marcaste con estrella. |
| **Marcar todos como leídos** | Quita los pendientes de todos los chats de la cuenta. |
| **Configuración** | Abre los ajustes. |
| **Salir de Wchat** | Cierra la app por completo. Dejan de llegar mensajes a este equipo hasta que la abras. |

**Opciones de un chat (flecha o clic derecho)**

| Opción | Qué hace |
| --- | --- |
| **Fijar** o **Desfijar** | Lo deja hasta arriba de la lista. Puedes fijar hasta tres. |
| **Archivar** o **Desarchivar** | Lo saca de la lista principal, o lo regresa. |
| **Marcar como leído** o **no leído** | Quita el pendiente, o lo deja como recordatorio. |
| **Silenciar notificaciones** | Deja de avisarte de ese chat. |
| **Vaciar chat en este equipo** | Borra los mensajes guardados aquí. En tu teléfono no cambia nada. |

### Escribirle a un número que no tienes guardado

<table>
  <tr>
    <td width="42%" valign="top"><img src="docs/img/numero.webp" alt="Un número escrito en el buscador con la opción Chatear con este número"></td>
    <td valign="top">

1. Escribe el número en **Buscar**.
2. Haz clic en **Chatear con este número**.

Con 10 dígitos se agrega sola la clave de tu país. Para otro país, empieza con `+` y su clave.

</td>
  </tr>
</table>

### Crear un grupo

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/img/nuevo-grupo.webp" alt="Ventana Nuevo grupo con el nombre y los participantes elegidos"></td>
    <td valign="top">

1. Abre el menú **⋮** de la lista y elige **Nuevo grupo**.
2. Escribe el nombre del grupo.
3. Marca a los participantes. Puedes buscarlos por nombre.
4. Haz clic en **Crear grupo**.

Para quitar a alguien antes de crearlo, haz clic en la **✕** junto a su nombre.

</td>
  </tr>
</table>

## Dentro de un chat

<p align="center">
  <img src="docs/img/chat.webp" alt="Un chat abierto con cada botón numerado" width="88%">
</p>

| | Botón | Qué hace |
| --- | --- | --- |
| 1 | **Foto y nombre** | Abre la información del contacto o del grupo. |
| 2 | **Videollamada** | Llama con video. |
| 3 | **Llamada** | Llama solo con voz. En los grupos no salen estos dos botones. |
| 4 | **Buscar** | Busca palabras dentro de este chat. |
| 5 | **Más opciones** | Abre el menú del chat. |
| 6 | **Emojis** | Emojis, GIF y stickers. |
| 7 | **Adjuntar** | Documento, fotos y videos, audio, contacto o encuesta. |
| 8 | **Mensajes rápidos** | Textos que mandas seguido. |
| 9 | **Cuadro de texto** | <kbd>Enter</kbd> envía y <kbd>Shift</kbd>+<kbd>Enter</kbd> baja de renglón. Puedes pegar o arrastrar archivos. Lo que dejes a medias se guarda como borrador. |
| 10 | **Micrófono** o **Enviar** | Sin texto, graba una nota de voz. Con texto, se vuelve el botón de enviar. |
| 11 | **Reaccionar** | Sale al pasar el mouse sobre un mensaje. |
| 12 | **Opciones del mensaje** | La flecha sale al pasar el mouse. También sirve el clic derecho. |

### Más opciones del chat

<table>
  <tr>
    <td width="44%" valign="top"><img src="docs/img/menu-chat.webp" alt="Menú de más opciones de un chat"></td>
    <td valign="top">

- **Info. del contacto.** Abre su información.
- **Buscar.** Busca en este chat.
- **Fijar**, **Archivar** y **Silenciar.** Igual que en la lista.
- **Archivos, enlaces y documentos.** Muestra todo lo que se ha compartido.
- **Vaciar chat en este equipo.** Borra los mensajes guardados aquí.
- **Cerrar chat.** Deja la conversación sin borrar nada.

</td>
  </tr>
</table>

### Buscar dentro del chat

<p align="center">
  <img src="docs/img/buscar-chat.webp" alt="Barra para buscar dentro de un chat" width="80%">
</p>

| | Botón | Qué hace | Tecla |
| --- | --- | --- | --- |
| 1 | **Anterior** | Va al resultado más viejo. | <kbd>Enter</kbd> |
| 2 | **Siguiente** | Va al resultado más nuevo. | <kbd>Shift</kbd>+<kbd>Enter</kbd> |
| 3 | **Cerrar** | Termina la búsqueda. | <kbd>Esc</kbd> |

## Opciones de un mensaje

<table>
  <tr>
    <td width="44%" valign="top">
      <img src="docs/img/menu-mensaje.webp" alt="Menú de opciones de un mensaje">
      <br><br>
      <img src="docs/img/reacciones.webp" alt="Reacciones rápidas con el botón de más">
    </td>
    <td valign="top">

- **👍 ❤️ 😂 😮 😢 🙏** Reaccionan al mensaje. Elige la misma otra vez para quitarla. La carita que sale junto al mensaje también tiene **＋**, con todos los emojis.
- **Responder.** Contesta citando ese mensaje.
- **Editar.** Corrige un texto tuyo durante los primeros 15 minutos.
- **Eliminar para todos.** Borra un mensaje tuyo también para los demás, hasta 2 días después.
- **Reenviar.** Lo manda a otro chat.
- **Copiar texto.** Lo copia para pegarlo donde quieras.
- **Guardar como mensaje rápido.** Lo agrega a tus mensajes rápidos.
- **Destacar mensaje.** Le pone una estrella para encontrarlo después.
- **Eliminar para mí.** Lo borra solo de este equipo.

En fotos, videos y documentos también salen **Abrir con la aplicación predeterminada** (documentos) y **Mostrar en carpeta**.

</td>
  </tr>
</table>

## Formato, menciones, emojis y stickers

**Formato.** Selecciona una parte del texto y aparece esta barra:

<p align="center">
  <img src="docs/img/formato.webp" alt="Barra de formato sobre el texto seleccionado" width="80%">
</p>

De izquierda a derecha: **negrita**, *cursiva*, ~~tachado~~, `monoespaciado`, código en línea, lista con viñetas, lista numerada y cita.

**Menciones.** En un grupo, escribe `@` y elige a la persona:

<p align="center">
  <img src="docs/img/menciones.webp" alt="Lista de personas del grupo al escribir arroba" width="56%">
</p>

**Emojis, GIF y stickers.** Los tres botones de abajo cambian de pestaña:

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/img/emojis.webp" alt="Selector de emojis"></td>
    <td width="50%" valign="top"><img src="docs/img/stickers.webp" alt="Selector de stickers"></td>
  </tr>
</table>

| Pestaña | Qué tiene |
| --- | --- |
| **Emojis** | Buscador en español, categorías y tus recientes. La mano ✋ cambia el tono de piel. |
| **GIF** | Los que has enviado y los que te han mandado en tus chats. |
| **Stickers** | *Favoritos*, *Recientes* y *En tus chats*. La flecha circular trae los favoritos de tu teléfono. La estrella agrega uno a favoritos, y también aparece en tu teléfono. |

## Enviar archivos y encuestas

<table>
  <tr>
    <td width="44%" valign="top"><img src="docs/img/adjuntar.webp" alt="Menú para adjuntar"></td>
    <td valign="top">

- **Documento.** Cualquier archivo, sin comprimir.
- **Fotos y videos.** Se ven dentro del chat.
- **Audio.** Un archivo de sonido.
- **Contacto.** La tarjeta de uno de tus contactos.
- **Encuesta.** Una pregunta con opciones.

También puedes arrastrar archivos a la ventana o pegarlos en el cuadro de texto.

</td>
  </tr>
</table>

Antes de enviar puedes revisar lo que elegiste:

<p align="center">
  <img src="docs/img/envio.webp" alt="Vista previa de las fotos antes de enviarlas" width="72%">
</p>

| | Botón | Qué hace |
| --- | --- | --- |
| 1 | **Cerrar** | Cancela sin enviar nada. |
| 2 | **Comentario** | Texto que acompaña al primer archivo. |
| 3 | **Miniaturas** | Elige cuál quieres ver en grande. |
| 4 | **✕** | Quita ese archivo. Sale al pasar el mouse. |
| 5 | **＋** | Agrega más, hasta 30 por envío. |
| 6 | **Enviar** | Manda todo. |

**Encuestas.** Escribe la pregunta y de 2 a 12 opciones. Si quieres una sola respuesta por persona, desmarca **Permitir varias respuestas**.

<p align="center">
  <img src="docs/img/encuesta.webp" alt="Ventana para crear una encuesta" width="50%">
</p>

## Notas de voz

Con el cuadro de texto vacío, haz clic en el micrófono para empezar a grabar.

<p align="center">
  <img src="docs/img/voz-grabando.webp" alt="Grabando una nota de voz" width="88%"><br>
  <img src="docs/img/voz-pausa.webp" alt="Nota de voz en pausa" width="88%">
</p>

| | Botón | Qué hace |
| --- | --- | --- |
| 1 | **Eliminar** | Tira la grabación. También con <kbd>Esc</kbd>. |
| 2 | **Pausar** o **Seguir grabando** | Detiene la grabación y la continúa donde se quedó. |
| 3 | **Escuchar lo grabado** | Sale cuando está en pausa, para revisar antes de enviar. |
| 4 | **Enviar** | Manda la nota de voz. |

Al escuchar una nota, haz clic o arrastra sobre la onda para moverte. El botón de velocidad cambia entre 1×, 1.5× y 2×. Al terminar, sigue sola la nota siguiente.

## Mensajes rápidos

Son textos que mandas seguido, como un saludo o tu horario.

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/img/rapidos.webp" alt="Lista de mensajes rápidos"></td>
    <td width="50%" valign="top"><img src="docs/img/rapido-nuevo.webp" alt="Ventana para crear un mensaje rápido"></td>
  </tr>
</table>

**Para usar uno:** haz clic en el rayo, o escribe `/` y su atajo, por ejemplo `/horario`. El texto se pone en el cuadro para que lo cambies antes de enviarlo.

| Botón | Qué hace |
| --- | --- |
| **＋** | Crea un mensaje rápido. |
| **Lápiz** | Cambia o elimina ese mensaje. |
| **Atajo** | La palabra que escribes después de `/`. Hasta 30 letras, sin espacios. |
| **Guardar** | Guarda los cambios. También con <kbd>Ctrl</kbd>+<kbd>Enter</kbd>. |

Sirven para todas tus cuentas. Si una es de empresa, también salen las respuestas rápidas de tu teléfono, con la marca *Empresa*.

## Información del contacto o del grupo

Haz clic en la foto o en el nombre, arriba del chat.

<table>
  <tr>
    <td width="33%" valign="top"><img src="docs/img/info.webp" alt="Información de un contacto"></td>
    <td width="33%" valign="top"><img src="docs/img/info-grupo.webp" alt="Información de un grupo"></td>
    <td width="33%" valign="top"><img src="docs/img/archivos.webp" alt="Archivos, enlaces y documentos de un chat"></td>
  </tr>
</table>

| Botón | Qué hace |
| --- | --- |
| **Notificaciones activadas** | Apágalo para silenciar ese chat. |
| **Archivos, enlaces y documentos** | Reúne lo compartido en tres pestañas: *Multimedia*, *Documentos* y *Enlaces*. |
| **Mensajes destacados** | Muestra los que marcaste con estrella en ese chat. |
| **Buscar en el chat** | Abre el buscador del chat. |
| **Etiquetas** | Haz clic en una para ponerla o quitarla. Luego puedes filtrar la lista de chats con ella. |
| **Crear etiqueta** | Pide un nombre y uno de ocho colores. |
| **Participantes** (grupos) | Haz clic en una persona para abrir su chat. *Admin* marca a los administradores. |
| **Salir del grupo** (grupos) | Está hasta abajo y pide confirmación. |

## Estados

<p align="center">
  <img src="docs/img/estados.webp" alt="Lista de estados y un estado abierto" width="100%">
</p>

| | Botón | Qué hace |
| --- | --- | --- |
| 1 | **＋** | Publica un estado de texto, una foto o un video. |
| 2 | **Pausar** o **Continuar** | Detiene el avance para verlo con calma. |
| 3 | **Cerrar** | Regresa a la lista. |
| 4 | **Siguiente** | Pasa al otro estado. La flecha de la izquierda regresa al anterior. |
| 5 | **Responder** | Le manda un mensaje a quien lo publicó. |

En los tuyos sale **vistas**: haz clic para ver quién lo vio.

**Estado de texto**

<p align="center">
  <img src="docs/img/estado-texto.webp" alt="Creador de estados de texto" width="60%">
</p>

| | Botón | Qué hace |
| --- | --- | --- |
| 1 | **Cerrar** | Sale sin publicar. |
| 2 | **T** | Cambia el tipo de letra. Hay cinco. |
| 3 | **Paleta** | Cambia el color de fondo. Hay doce. |
| 4 | **Enviar** | Lo publica por 24 horas. |

El texto puede tener hasta 700 letras. Los videos deben ser MP4, de 60 segundos y 64 MB como máximo.

## Canales

<p align="center">
  <img src="docs/img/canales.webp" alt="Lista de canales y un canal abierto" width="100%">
</p>

Aquí salen los canales que sigues desde tu teléfono. Puedes leerlos, buscar en ellos y reaccionar.

Con clic derecho sobre un canal:

| Opción | Qué hace |
| --- | --- |
| **Info. del canal** | Muestra su descripción y cuántos lo siguen. |
| **Silenciar** o **Activar notificaciones** | Quita o pone los avisos. |
| **Dejar de seguir** | Lo quita de tu lista. Pide confirmación. |

## Llamadas y videollamadas

Para llamar, abre el chat de la persona y usa los botones de arriba: la cámara llama con video y el teléfono solo con voz.

### Cuando te llaman

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/img/entrante-video.webp" alt="Aviso de videollamada entrante con tres botones"></td>
    <td valign="top">

1. **Contestar con video.** Solo sale en las videollamadas.
2. **Contestar.** En una videollamada, contesta con tu cámara apagada.
3. **Rechazar.** También con <kbd>Esc</kbd>.

</td>
  </tr>
</table>

Si contestas mientras estás en otra llamada, la primera se cuelga.

### En una videollamada

<p align="center">
  <img src="docs/img/videollamada.webp" alt="Videollamada en curso con cada botón numerado" width="90%">
</p>

| | Botón | Qué hace |
| --- | --- | --- |
| 1 | **Silenciar el micrófono** | Dejan de oírte. Otro clic lo vuelve a activar. |
| 2 | **Apagar la cámara** | Dejan de verte y la llamada sigue. Otro clic la enciende. |
| 3 | **Cambiar de cámara** | Pasa a la siguiente. Solo sale si tienes más de una. |
| 4 | **Girar la imagen** | Endereza el video de la otra persona si se ve de lado. |
| 5 | **Colgar** | Termina la llamada. |

La calidad se ajusta sola a tu internet. Si cierras la ventana, la cámara se apaga y la llamada sigue con voz.

### En una llamada de voz

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/img/llamada.webp" alt="Llamada de voz en curso con cada botón numerado"></td>
    <td width="50%" valign="top"><img src="docs/img/piden-video.webp" alt="Aviso de que la otra persona quiere pasar a videollamada"></td>
  </tr>
  <tr>
    <td valign="top">

1. **Silenciar el micrófono.**
2. **Pasar a videollamada.** Enciende tu cámara y le pide a la otra persona que acepte el video.
3. **Colgar.**

</td>
    <td valign="top">

Si la otra persona quiere pasar a video, sale este aviso:

- **Encender cámara.** Acepta y manda tu imagen.
- **Ahora no.** Sigues solo con voz.

</td>
  </tr>
</table>

### Historial

<p align="center">
  <img src="docs/img/llamadas.webp" alt="Historial de llamadas" width="80%">
</p>

| | Botón | Qué hace |
| --- | --- | --- |
| 1 | **Sincronizar con el teléfono** | Trae el historial de llamadas de tu teléfono. |
| 2 | **Llamar** | Llama otra vez a esa persona. Si fue videollamada, el botón es una cámara y llama con video. |

Haz clic en el nombre para abrir su chat. Las llamadas perdidas salen en rojo.

## Ver fotos y documentos

Haz clic en una foto, un video o un documento para verlo sin salir de la app.

<p align="center">
  <img src="docs/img/visor.webp" alt="Visor de fotos con cada botón numerado" width="90%">
</p>

| | Botón | Qué hace | Tecla |
| --- | --- | --- | --- |
| 1 | **Alejar** | Hace la imagen más chica. | <kbd>−</kbd> |
| 2 | **Porcentaje** | La ajusta a la ventana. | <kbd>0</kbd> |
| 3 | **Acercar** | La hace más grande. También con la rueda del mouse. | <kbd>+</kbd> |
| 4 | **Mostrar en carpeta** | Abre la carpeta donde se guardó. | |
| 5 | **Abrir con la aplicación predeterminada** | La abre en el programa que usa Windows. | |
| 6 | **Cerrar** | Regresa al chat. | <kbd>Esc</kbd> |

También muestra PDF, Word, Excel, PowerPoint, texto y el contenido de un ZIP:

<p align="center">
  <img src="docs/img/documento.webp" alt="Un PDF abierto dentro de la app" width="80%">
</p>

## Configuración

<table>
  <tr>
    <td width="48%" valign="top"><img src="docs/img/config-general.webp" alt="Configuración: mensajes rápidos, avisos, videollamadas, sincronización, versión y cuenta"></td>
    <td valign="top">

**General**

- **Nuevo mensaje rápido.** Agrega uno. El lápiz cambia los que ya tienes.
- **Avisos de mensajes y llamadas.** Muestra las notificaciones de Windows.
- **Sincronizar agenda de contactos.** Trae los nombres de tu teléfono.
- **Cámara.** Elige cuál usar en las videollamadas.
- **Probar cámara.** Te muestra tu imagen como la verá la otra persona.
- **Seguir sincronizando al cerrar la ventana.** La app se queda junto al reloj y siguen llegando los mensajes.
- **Abrir al iniciar Windows.** Arranca sola al prender la computadora.
- **Anclar a la barra de tareas.** Deja el icono fijo. Windows te pide confirmarlo.
- **Salir de Wchat.** Cierra la app por completo.
- **Ver versiones nuevas.** Abre la página de descargas.

Los botones de **Cuenta** están explicados en [Varias cuentas](#varias-cuentas).

</td>
  </tr>
</table>

Así se ve la prueba de la cámara. La imagen no sale de tu computadora:

<p align="center">
  <img src="docs/img/probar-camara.webp" alt="Prueba de la cámara en Configuración, con la imagen y su tamaño" width="70%">
</p>

<table>
  <tr>
    <td width="48%" valign="top"><img src="docs/img/config-colores.webp" alt="Configuración: temas, colores y fondos"></td>
    <td valign="top">

**Colores y fondo**

- **Tema de color.** 26 temas: 15 claros y 11 oscuros.
- **Color de acento.** El color de botones y avisos.
- **Color de tus burbujas** y **de las recibidas.** El fondo de los mensajes. El ejemplo de abajo cambia al momento.
- **Dibujos de fondo.** Pone o quita los dibujos del chat.
- **Elegir foto.** Usa una foto tuya de fondo.
- **Fotos**, **Degradados** y **Colores.** Fondos listos para usar.
- **El del tema.** Regresa al fondo del tema.
- **Opacidad del vidrio** y **Desenfoque.** Qué tan transparentes son los paneles.
- **Modo.** Claro, oscuro o según el sistema.
- **Restablecer colores.** Deja todo como venía.

</td>
  </tr>
</table>

Así se ven los temas *Cerezo*, *Océano*, *Cielo* y *Atardecer*:

<p align="center">
  <img src="docs/img/temas.webp" alt="Cuatro temas de color: Cerezo, Océano, Cielo y Atardecer" width="100%">
</p>

Y el tema *Oscuro*:

<p align="center">
  <img src="docs/img/principal-oscuro.webp" alt="La ventana principal con el tema Oscuro" width="100%">
</p>

## El icono junto al reloj

Al cerrar la ventana, Wchat sigue abierto junto al reloj de Windows y los mensajes siguen llegando.

| Acción | Qué hace |
| --- | --- |
| **Clic** | Abre la ventana. |
| **Clic derecho → Abrir Wchat** | Abre la ventana. |
| **Clic derecho → Salir** | Cierra la app por completo. |

## Atajos de teclado

| Tecla | Dónde | Qué hace |
| --- | --- | --- |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> | En toda la app | Va al buscador de chats. |
| <kbd>Enter</kbd> | Al escribir | Envía el mensaje. |
| <kbd>Shift</kbd>+<kbd>Enter</kbd> | Al escribir | Baja de renglón. |
| <kbd>Ctrl</kbd>+<kbd>B</kbd> | Al escribir | Negrita. |
| <kbd>Ctrl</kbd>+<kbd>I</kbd> | Al escribir | Cursiva. |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>X</kbd> | Al escribir | Tachado. |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd> | Al escribir | Monoespaciado. |
| <kbd>/</kbd> | Al escribir | Busca un mensaje rápido. |
| <kbd>@</kbd> | En un grupo | Menciona a alguien. |
| <kbd>←</kbd> <kbd>→</kbd> | En los estados | Anterior y siguiente. |
| <kbd>Espacio</kbd> | En los estados | Pausa o continúa. |
| <kbd>+</kbd> <kbd>−</kbd> <kbd>0</kbd> | En el visor | Acerca, aleja y ajusta. |
| <kbd>Esc</kbd> | En ventanas y visores | Cierra o cancela. |

## Qué se guarda y dónde

Todo queda en `%APPDATA%\mx.com.prismn.wchat`. Las cuentas que agregues van en la carpeta `profiles`. Nada pasa por un servidor propio.

Los chats se guardan **sin cifrar**: quien pueda entrar a tu sesión de Windows puede leerlos. Usa contraseña en tu equipo.

| También cambia en tu teléfono | Solo cambia en este equipo |
| --- | --- |
| Leído, no leído, fijar, archivar y silenciar | Etiquetas y mensajes destacados |
| Reacciones, ediciones y *Eliminar para todos* | *Vaciar chat* y *Eliminar para mí* |
| Stickers favoritos | Colores, fondos y nombres de las cuentas |

## Lo que todavía no hace

- Llamar a un grupo.
- Votar en encuestas. Puedes crearlas y verlas, pero se vota en el teléfono.
- Seguir canales nuevos o publicar en ellos. Se hace en el teléfono.
- Buscar GIF en internet.

## Compilar en Windows

Necesitas Rust 1.95 o posterior y las Build Tools de Visual Studio con C++ y CMake.

```powershell
cargo install tauri-cli --version 2.13.1 --locked
cargo tauri build --bundles nsis
```

El instalador queda en `target\release\bundle\nsis`. Tiene tres casillas: icono en el escritorio, anclar a la barra de tareas y abrir al iniciar Windows.

### Publicar una versión en GitHub

GitHub compila y prueba el instalador con cada cambio. Para publicarlo en [Releases](https://github.com/TecnoGM-dev/Wchat/releases):

1. Cambia la versión en `Cargo.toml` y las novedades en `NOTAS.txt`.
2. Corre `cargo check`, que pone la misma versión en `Cargo.lock`, y sube los cambios.
3. Sube una etiqueta con esa versión: `git tag v1.1.1` y `git push origin v1.1.1`.

### Actualizar desde una carpeta

<table>
  <tr>
    <td width="42%" valign="top"><img src="docs/img/actualizacion.webp" alt="Aviso de que hay una versión nueva lista"></td>
    <td valign="top">

`tools\build.ps1` compila el código que está en `C:\Wchat\src\Wchat` y deja cada versión en `C:\Wchat\actualizaciones`. Si esa carpeta existe, Wchat la revisa al abrir y cada 10 minutos.

Cuando hay una versión nueva sale este aviso. Haz clic en él para instalarla, o se instala sola al cerrar la ventana.

Para usar otra carpeta o una dirección https, define la variable `WCHAT_ACTUALIZACIONES`.

</td>
  </tr>
</table>

## Licencias de terceros

Los lectores de documentos están en `ui/vendor`, cada uno con su licencia. Los fondos son de Unsplash y sus créditos están en `ui/fondos/CREDITOS.txt`.

---

Publicado por Prismn Mexico.
