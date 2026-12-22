// Menciones: en el texto llegan como "@10000000000001" (el identificador de la persona, no su nombre). Aquí se
// reconocen para mostrar el nombre en los avisos y para saber de quién hay que averiguar el número.
use crate::perfiles::WaState;

/// Menciones de un texto: posición del "@", final y dígitos. No cuentan los correos ni los números cortos.
fn buscar(texto: &str) -> Vec<(usize, usize, &str)> {
    let b = texto.as_bytes();
    let palabra = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let mut v = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'@' || palabra(texto[..i].chars().next_back()) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if (7..=20).contains(&(j - i - 1)) && !palabra(texto[j..].chars().next()) {
            v.push((i, j, &texto[i + 1..j]));
        }
        i = j;
    }
    v
}

/// Identificadores posibles de las personas mencionadas (el nuevo y el de número de teléfono).
pub fn identificadores(texto: &str) -> Vec<String> {
    buscar(texto).into_iter().flat_map(|(_, _, d)| [format!("{d}@lid"), format!("{d}@s.whatsapp.net")]).collect()
}

/// El texto con los nombres en lugar de los números. `nombre` devuelve `None` para dejar el número como está.
fn con_nombres(texto: &str, nombre: impl Fn(&str) -> Option<String>) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut desde = 0;
    for (a, b, digitos) in buscar(texto) {
        if let Some(n) = nombre(digitos) {
            salida.push_str(&texto[desde..a]);
            salida.push('@');
            salida.push_str(&n);
            desde = b;
        }
    }
    salida.push_str(&texto[desde..]);
    salida
}

fn es_mio(wa: &WaState, digitos: &str) -> bool {
    let Some(c) = wa.cliente() else { return false };
    [c.pn(), c.lid()].into_iter().flatten().any(|j| j.to_non_ad().to_string().split('@').next() == Some(digitos))
}

/// ¿El mensaje menciona a esta cuenta?
pub fn me_menciona(wa: &WaState, texto: &str) -> bool {
    buscar(texto).iter().any(|(_, _, d)| es_mio(wa, d))
}

/// Texto para un aviso, con los nombres de las personas mencionadas.
pub fn para_aviso(wa: &WaState, texto: &str) -> String {
    con_nombres(texto, |d| {
        if es_mio(wa, d) {
            return Some("Tú".into());
        }
        let (lid, pn) = (format!("{d}@lid"), format!("{d}@s.whatsapp.net"));
        wa.prefs
            .nombre(&lid)
            .or_else(|| wa.prefs.nombre(&pn))
            .or_else(|| wa.prefs.telefono(&lid).map(|t| crate::formato_numero(&t)))
            .or_else(|| match d.len() {
                10..=13 => Some(crate::formato_numero(d)),
                14.. => Some("Contacto".into()),
                _ => None,
            })
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn reconoce_las_menciones() {
        let t = "Hola @10000000000001, ¿vienes con @5215511111111? escribe a a@5215511111111.mx o al @123";
        let d: Vec<&str> = buscar(t).into_iter().map(|x| x.2).collect();
        assert_eq!(d, ["10000000000001", "5215511111111"]);
        assert!(buscar("@10000000000001abc y ñ@10000000000001").is_empty());
        assert_eq!(identificadores("@10000000000001"), ["10000000000001@lid", "10000000000001@s.whatsapp.net"]);
    }

    #[test]
    fn pone_los_nombres() {
        let n = |d: &str| (d == "10000000000001").then(|| "Ana".to_string());
        assert_eq!(con_nombres("¡@10000000000001! y @99999999", n), "¡@Ana! y @99999999");
        assert_eq!(con_nombres("sin menciones", n), "sin menciones");
    }
}
