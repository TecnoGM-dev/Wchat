// Búsqueda de texto completo con Tantivy: índice local, dentro del mismo
// programa, sin servicios externos. Los JSON Lines de store.rs siguen siendo
// la fuente de verdad; este índice se puede reconstruir desde ellos.
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::{Field, STORED, STRING, Schema, TEXT, Value};
use tantivy::{Index, IndexReader, IndexWriter, TantivyDocument, Term, doc};

use crate::store::Msg;

#[derive(Serialize, Clone)]
pub struct Hit {
    pub id: String,
    pub chat: String,
    pub text: String,
    pub ts: i64,
}

pub struct Search {
    index: Index,
    writer: Mutex<IndexWriter>,
    reader: IndexReader,
    f_id: Field,
    f_chat: Field,
    f_text: Field,
    f_ts: Field,
}

impl Search {
    pub fn open(dir: &Path) -> tantivy::Result<Self> {
        let mut sb = Schema::builder();
        let f_id = sb.add_text_field("id", STRING | STORED);
        let f_chat = sb.add_text_field("chat", STRING | STORED);
        let f_text = sb.add_text_field("text", TEXT | STORED);
        let f_ts = sb.add_i64_field("ts", STORED);
        let schema = sb.build();

        std::fs::create_dir_all(dir).map_err(tantivy::TantivyError::from)?;
        let index = match Index::open_in_dir(dir) {
            Ok(i) => i,
            Err(_) => Index::create_in_dir(dir, schema)?,
        };
        let writer = index.writer(50_000_000)?;
        let reader = index.reader()?;
        Ok(Self {
            index,
            writer: Mutex::new(writer),
            reader,
            f_id,
            f_chat,
            f_text,
            f_ts,
        })
    }

    /// Indexa un mensaje y lo deja visible a las búsquedas.
    pub fn add(&self, m: &Msg) -> tantivy::Result<()> {
        self.add_many(std::slice::from_ref(m))
    }

    /// Indexa varios mensajes con un solo commit (útil al sincronizar historial).
    pub fn add_many(&self, msgs: &[Msg]) -> tantivy::Result<()> {
        if msgs.is_empty() {
            return Ok(());
        }
        let mut w = self.writer.lock().unwrap();
        for m in msgs {
            w.add_document(doc!(
                self.f_id => m.id.as_str(),
                self.f_chat => m.chat.as_str(),
                self.f_text => m.buscable(),
                self.f_ts => m.ts,
            ))?;
        }
        w.commit()?;
        drop(w);
        self.reader.reload()?;
        Ok(())
    }

    /// Quita del índice un mensaje (eliminado en este equipo).
    pub fn eliminar(&self, id: &str) -> tantivy::Result<()> {
        let mut w = self.writer.lock().unwrap();
        w.delete_term(Term::from_field_text(self.f_id, id));
        w.commit()?;
        drop(w);
        self.reader.reload()?;
        Ok(())
    }

    /// Quita del índice todos los mensajes de una conversación (vaciada en este equipo).
    pub fn eliminar_chat(&self, chat: &str) -> tantivy::Result<()> {
        let mut w = self.writer.lock().unwrap();
        w.delete_term(Term::from_field_text(self.f_chat, chat));
        w.commit()?;
        drop(w);
        self.reader.reload()?;
        Ok(())
    }

    /// Borra todo el índice de esta cuenta (al cerrar sesión).
    pub fn clear(&self) -> tantivy::Result<()> {
        let mut w = self.writer.lock().unwrap();
        w.delete_all_documents()?;
        w.commit()?;
        drop(w);
        self.reader.reload()?;
        Ok(())
    }

    /// Número de mensajes indexados.
    pub fn num_docs(&self) -> u64 {
        self.reader.searcher().num_docs()
    }

    /// Búsqueda por palabras en el texto de todos los mensajes; hasta 50 resultados.
    pub fn query(&self, q: &str, limit: usize) -> tantivy::Result<Vec<Hit>> {
        let q = q.trim();
        if q.is_empty() {
            return Ok(Vec::new());
        }
        let searcher = self.reader.searcher();
        let parser = QueryParser::for_index(&self.index, vec![self.f_text]);
        let query = parser.parse_query(q)?;
        let top = searcher.search(&query, &TopDocs::with_limit(limit).order_by_score())?;
        let mut hits = Vec::with_capacity(top.len());
        for (_score, addr) in top {
            let d: TantivyDocument = searcher.doc(addr)?;
            let get_s = |f: Field| {
                d.get_first(f)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            hits.push(Hit {
                id: get_s(self.f_id),
                chat: get_s(self.f_chat),
                text: get_s(self.f_text),
                ts: d.get_first(self.f_ts).and_then(|v| v.as_i64()).unwrap_or(0),
            });
        }
        Ok(hits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(id: &str, chat: &str, text: &str, ts: i64) -> Msg {
        Msg {
            id: id.into(),
            chat: chat.into(),
            sender: String::new(),
            from_me: false,
            text: text.into(),
            ts,
            media: None,
            ..Default::default()
        }
    }

    #[test]
    fn busca_por_palabra_y_devuelve_chat() {
        let dir = std::env::temp_dir().join(format!("glass-search-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let s = Search::open(&dir).expect("abrir índice");
        s.add(&msg("1", "521@s", "nos vemos mañana en la oficina", 100)).unwrap();
        s.add(&msg("2", "522@s", "la factura llega el viernes", 200)).unwrap();
        s.add(&msg("3", "521@s", "llevo la factura impresa", 300)).unwrap();

        let hits = s.query("factura", 50).unwrap();
        assert_eq!(hits.len(), 2);
        assert!(hits.iter().any(|h| h.chat == "522@s" && h.ts == 200));
        assert!(hits.iter().any(|h| h.chat == "521@s" && h.ts == 300));
        assert!(s.query("", 50).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
