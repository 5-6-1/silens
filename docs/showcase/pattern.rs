// A small, readable example used in the README screenshot.
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct Workspace {
    documents: BTreeMap<String, Document>,
}

impl Workspace {
    pub fn open(&mut self, path: &str) -> Result<&Document, OpenError> {
        let text = std::fs::read_to_string(path)?;
        let document = Document::new(path, text);
        Ok(self.documents.entry(path.to_owned()).or_insert(document))
    }

    pub fn save_all(&mut self) -> Result<usize, SaveError> {
        let mut saved = 0;
        for document in self.documents.values_mut() {
            if document.dirty {
                document.write_back()?;
                saved += 1;
            }
        }
        Ok(saved)
    }

    pub fn find(&self, query: &str) -> Vec<Match> {
        self.documents
            .values()
            .flat_map(|doc| doc.find(query))
            .collect()
    }

    pub fn dirty_count(&self) -> usize {
        self.documents.values().filter(|doc| doc.dirty).count()
    }

    pub fn close(&mut self, path: &str) -> Option<Document> {
        self.documents.remove(path)
    }
}

impl std::fmt::Display for Workspace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} documents, {} dirty",
            self.documents.len(),
            self.dirty_count()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_workspace_is_clean() {
        assert_eq!(Workspace::default().dirty_count(), 0);
    }
}
