use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fmt};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const FORMAT_VERSION: u32 = 1;
pub const MAX_TITLE: usize = 100;
pub const MAX_COMMAND_UNITS: usize = 8_000;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub id: u64,
    pub title: String,
    pub command: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Catalog {
    version: u32,
    next_id: u64,
    entries: Vec<Entry>,
}

impl Default for Catalog {
    fn default() -> Self {
        Self {
            version: FORMAT_VERSION,
            next_id: 1,
            entries: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogError {
    InvalidTitle,
    EmptyCommand,
    InvalidCommand,
    LongCommand,
    MissingEntry,
    TooManyEntries,
    InvalidFile,
    UnsupportedVersion,
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidTitle => "Informe um título de até 100 caracteres em uma linha.",
            Self::EmptyCommand => "Digite o comando que deseja salvar.",
            Self::InvalidCommand => "O comando contém um caractere NUL.",
            Self::LongCommand => "O comando excede o limite de 8.000 unidades UTF-16.",
            Self::MissingEntry => "Este comando não está mais no catálogo.",
            Self::TooManyEntries => "O catálogo atingiu o limite de identificadores.",
            Self::InvalidFile => "O catálogo contém registros inválidos.",
            Self::UnsupportedVersion => {
                "Esta versão do Órbita não reconhece o formato do catálogo."
            }
        })
    }
}

impl std::error::Error for CatalogError {}

pub fn validate_command(command: &str) -> Result<(), CatalogError> {
    if command.trim().is_empty() {
        return Err(CatalogError::EmptyCommand);
    }
    if command.contains('\0') {
        return Err(CatalogError::InvalidCommand);
    }
    if command.encode_utf16().count() > MAX_COMMAND_UNITS {
        return Err(CatalogError::LongCommand);
    }
    Ok(())
}

fn validate_title(title: &str) -> Result<(), CatalogError> {
    if title.is_empty() || title.chars().count() > MAX_TITLE || title.chars().any(char::is_control)
    {
        return Err(CatalogError::InvalidTitle);
    }
    Ok(())
}

impl Catalog {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get(&self, id: u64) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn save_entry(
        &mut self,
        id: Option<u64>,
        title: &str,
        command: &str,
    ) -> Result<u64, CatalogError> {
        let title = title.trim();
        validate_title(title)?;
        validate_command(command)?;
        if let Some(id) = id {
            let entry = self
                .entries
                .iter_mut()
                .find(|entry| entry.id == id)
                .ok_or(CatalogError::MissingEntry)?;
            entry.title = title.to_owned();
            entry.command = command.to_owned();
            return Ok(id);
        }
        let id = self.next_id;
        self.next_id = id.checked_add(1).ok_or(CatalogError::TooManyEntries)?;
        self.entries.insert(
            0,
            Entry {
                id,
                title: title.to_owned(),
                command: command.to_owned(),
            },
        );
        Ok(id)
    }

    pub fn remove(&mut self, id: u64) -> Result<(), CatalogError> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.id == id)
            .ok_or(CatalogError::MissingEntry)?;
        self.entries.remove(index);
        Ok(())
    }

    pub fn validate(&self) -> Result<(), CatalogError> {
        if self.version != FORMAT_VERSION {
            return Err(CatalogError::UnsupportedVersion);
        }
        let mut ids = HashSet::new();
        if self.next_id == 0
            || self.entries.iter().any(|entry| {
                entry.id == 0
                    || entry.id >= self.next_id
                    || !ids.insert(entry.id)
                    || entry.title != entry.title.trim()
                    || validate_title(&entry.title).is_err()
                    || validate_command(&entry.command).is_err()
            })
        {
            return Err(CatalogError::InvalidFile);
        }
        Ok(())
    }
}

fn normalize(text: &str) -> String {
    text.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn search_keys(catalog: &Catalog) -> Vec<String> {
    catalog
        .entries()
        .iter()
        .map(|entry| normalize(&format!("{}\n{}", entry.title, entry.command)))
        .collect()
}

pub fn matching_indices(keys: &[String], query: &str) -> Vec<usize> {
    let normalized = normalize(query);
    let terms: Vec<_> = normalized.split_whitespace().collect();
    keys.iter()
        .enumerate()
        .filter(|(_, key)| terms.iter().all(|term| key.contains(term)))
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_edits_and_deletes_by_stable_id_even_with_duplicate_titles() {
        let mut catalog = Catalog::default();
        let first = catalog.save_entry(None, " Logs ", "Get-Content x").unwrap();
        let second = catalog.save_entry(None, "Logs", "Get-Content y").unwrap();
        assert_eq!(catalog.entries()[0].id, second);
        catalog
            .save_entry(Some(first), "Novo título", " versão ;\r\n ")
            .unwrap();
        assert_eq!(catalog.get(first).unwrap().command, " versão ;\r\n ");
        assert_eq!(catalog.get(second).unwrap().title, "Logs");
        catalog.remove(second).unwrap();
        assert_eq!(catalog.remove(second), Err(CatalogError::MissingEntry));
        assert_eq!(
            catalog.save_entry(Some(second), "Novo", "ls"),
            Err(CatalogError::MissingEntry)
        );
        assert!(catalog.save_entry(None, "Novo", "ls").unwrap() > second);
    }

    #[test]
    fn validates_inputs_without_mutating_catalog() {
        let mut catalog = Catalog::default();
        assert_eq!(
            catalog.save_entry(None, "  ", "pwd"),
            Err(CatalogError::InvalidTitle)
        );
        assert_eq!(
            catalog.save_entry(None, "Título\nOutro", "pwd"),
            Err(CatalogError::InvalidTitle)
        );
        assert_eq!(
            catalog.save_entry(None, &"Á".repeat(MAX_TITLE + 1), "pwd"),
            Err(CatalogError::InvalidTitle)
        );
        assert_eq!(
            catalog.save_entry(None, "Título", " \n"),
            Err(CatalogError::EmptyCommand)
        );
        assert_eq!(validate_command("ok\0"), Err(CatalogError::InvalidCommand));
        assert!(validate_command(&"🚀".repeat(MAX_COMMAND_UNITS / 2)).is_ok());
        assert_eq!(
            validate_command(&"🚀".repeat(MAX_COMMAND_UNITS / 2 + 1)),
            Err(CatalogError::LongCommand)
        );
        assert_eq!(catalog, Catalog::default());
    }

    #[test]
    fn matches_all_terms_across_fields_and_ignores_diacritics() {
        let mut catalog = Catalog::default();
        catalog
            .save_entry(None, "Emissão", "claude --resume fluxo")
            .unwrap();
        catalog
            .save_entry(None, "Terminal", "Get-Location")
            .unwrap();
        let keys = search_keys(&catalog);
        assert_eq!(matching_indices(&keys, "  EMISSAO  --resume "), vec![1]);
        assert_eq!(
            matching_indices(&keys, "emissão Get-Loc"),
            Vec::<usize>::new()
        );
        assert_eq!(matching_indices(&keys, "  "), vec![0, 1]);
        assert_eq!(matching_indices(&keys, "TERminal"), vec![0]);
    }

    #[test]
    fn rejects_corrupt_ids_and_versions() {
        let mut catalog = Catalog::default();
        catalog.save_entry(None, "Um", "pwd").unwrap();
        catalog.save_entry(None, "Dois", "ls").unwrap();
        catalog.entries[0].id = catalog.entries[1].id;
        assert_eq!(catalog.validate(), Err(CatalogError::InvalidFile));
        catalog.version = 2;
        assert_eq!(catalog.validate(), Err(CatalogError::UnsupportedVersion));
    }
}
