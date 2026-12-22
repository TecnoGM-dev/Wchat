// Bitácora local para saber qué pasó en una copia instalada: conexiones, sincronizaciones y actualizaciones. Lleva
// solo conteos y estados, nunca nombres, números ni mensajes, y no sale del equipo.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

static ARCHIVO: OnceLock<Mutex<PathBuf>> = OnceLock::new();
/// Al pasar de aquí se empieza otro y solo se conserva el anterior.
const MAXIMO: u64 = 256 * 1024;

pub fn iniciar(dir: &Path) {
    let _ = ARCHIVO.set(Mutex::new(dir.join("bitacora.log")));
}

pub fn anotar(linea: impl AsRef<str>) {
    let linea = linea.as_ref();
    eprintln!("[wchat] {linea}");
    let Some(ruta) = ARCHIVO.get().and_then(|m| m.lock().ok()) else { return };
    escribir(&ruta, crate::now_secs(), linea);
}

fn escribir(ruta: &Path, ahora: i64, linea: &str) {
    if std::fs::metadata(ruta).is_ok_and(|m| m.len() > MAXIMO) {
        let _ = std::fs::rename(ruta, ruta.with_file_name("bitacora-anterior.log"));
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(ruta) {
        let _ = writeln!(f, "{} {linea}", fecha_utc(ahora));
    }
}

/// "2026-12-17 18:09:17Z" a partir de segundos desde 1970.
fn fecha_utc(t: i64) -> String {
    let (dias, resto) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    // Días a fecha civil (algoritmo de Howard Hinnant).
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let d = z.rem_euclid(146_097);
    let a = (d - d / 1_460 + d / 36_524 - d / 146_096) / 365;
    let del_anio = d - (365 * a + a / 4 - a / 100);
    let m = (5 * del_anio + 2) / 153;
    let dia = del_anio - (153 * m + 2) / 5 + 1;
    let mes = if m < 10 { m + 3 } else { m - 9 };
    let anio = a + era * 400 + i64::from(mes <= 2);
    format!("{anio:04}-{mes:02}-{dia:02} {:02}:{:02}:{:02}Z", resto / 3600, resto % 3600 / 60, resto % 60)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn anota_con_fecha_y_no_crece_sin_fin() {
        assert_eq!(fecha_utc(0), "1970-01-01 00:00:00Z");
        assert_eq!(fecha_utc(1_709_210_096), "2024-02-29 12:34:56Z");
        assert_eq!(fecha_utc(1_798_761_599), "2026-12-31 23:59:59Z");
        let dir = std::env::temp_dir().join(format!("wa-bitacora-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("bitacora.log");
        std::fs::write(&ruta, vec![b'x'; MAXIMO as usize + 1]).unwrap();
        escribir(&ruta, 0, "uno");
        escribir(&ruta, 1, "dos");
        assert_eq!(std::fs::read_to_string(&ruta).unwrap(), "1970-01-01 00:00:00Z uno\n1970-01-01 00:00:01Z dos\n");
        assert!(dir.join("bitacora-anterior.log").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
