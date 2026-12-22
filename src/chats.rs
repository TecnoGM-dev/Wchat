// Acciones sobre una conversación: buscar dentro de ella y abrir un resultado, vaciarla o borrar un
// mensaje solo en este equipo, y mostrar un archivo descargado en su carpeta.
use std::path::Path;

use tauri::State;

use crate::media;
use crate::perfiles::Perfiles;
use crate::store::Msg;

/// Mensajes de la conversación que contienen el texto (del más reciente al más antiguo).
#[tauri::command(async)]
pub fn buscar_en_chat(state: State<'_, Perfiles>, perfil: String, chat: String, texto: String) -> Result<Vec<Msg>, String> {
    let wa = state.cuenta(&perfil)?;
    Ok(wa.store.buscar(&chat, &texto))
}

/// Mensajes desde un momento hasta el final, para mostrar un resultado de búsqueda en su lugar.
#[tauri::command(async)]
pub fn get_desde(state: State<'_, Perfiles>, perfil: String, chat: String, ts: i64) -> Result<Vec<Msg>, String> {
    let wa = state.cuenta(&perfil)?;
    let mut v = wa.store.desde(&chat, ts);
    media::marcar_locales(&wa, &mut v);
    wa.extras.aplicar(&mut v);
    Ok(v)
}

/// Vacía la conversación en este equipo (no la borra del teléfono).
#[tauri::command]
pub fn vaciar_chat(state: State<'_, Perfiles>, perfil: String, chat: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    wa.store.vaciar(&chat).map_err(|e| e.to_string())?;
    let _ = wa.search.eliminar_chat(&chat);
    Ok(())
}

/// Elimina un mensaje solo en este equipo.
#[tauri::command]
pub fn eliminar_para_mi(state: State<'_, Perfiles>, perfil: String, chat: String, id: String) -> Result<bool, String> {
    let wa = state.cuenta(&perfil)?;
    let quitado = wa.store.eliminar(&chat, &id).map_err(|e| e.to_string())?;
    if quitado {
        let _ = wa.search.eliminar(&id);
    }
    Ok(quitado)
}

/// Abre el explorador de archivos con el archivo seleccionado.
#[tauri::command]
pub fn mostrar_en_carpeta(state: State<'_, Perfiles>, perfil: String, ruta: String) -> Result<(), String> {
    let wa = state.cuenta(&perfil)?;
    let base = media::carpeta(&wa).canonicalize().map_err(|_| "Todavía no hay archivos descargados".to_string())?;
    let r = Path::new(&ruta).canonicalize().map_err(|_| "El archivo ya no existe".to_string())?;
    if !r.starts_with(&base) {
        return Err("Solo se muestran archivos de esta cuenta".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{ruta}\""))
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        open::that(Path::new(&ruta).parent().unwrap_or(&base)).map_err(|e| e.to_string())
    }
}

/// Un mensaje con sus palomitas, reacciones y edición al día (para refrescar solo esa burbuja).
#[tauri::command(async)]
pub fn mensaje(state: State<'_, Perfiles>, perfil: String, chat: String, id: String) -> Result<Option<Msg>, String> {
    let wa = state.cuenta(&perfil)?;
    let Some(m) = wa.store.find(&chat, &id) else { return Ok(None) };
    let mut v = vec![m];
    media::marcar_locales(&wa, &mut v);
    wa.extras.aplicar(&mut v);
    Ok(v.pop())
}
