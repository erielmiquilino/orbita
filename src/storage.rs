use crate::{
    catalog::{Catalog, CatalogError},
    contracts::{CatalogChange, CatalogWriter, SaveRequest},
};
use std::{
    error::Error,
    fmt,
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};
use tempfile::NamedTempFile;

const CATALOG_FILE: &str = "comandos.json";

pub struct Store {
    directory: PathBuf,
    _lock: File,
    writes: Mutex<()>,
}

#[derive(Debug)]
pub enum StorageError {
    AlreadyOpen,
    StaleCatalog,
    Io(io::Error),
    Json(serde_json::Error),
    InvalidCatalog(CatalogError),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyOpen => {
                f.write_str("O Órbita já está aberto para este catálogo. Use o ícone na bandeja.")
            }
            Self::StaleCatalog => {
                f.write_str("O catálogo no disco mudou. Reabra o Órbita antes de salvar.")
            }
            Self::Io(error) => write!(f, "Falha ao acessar o catálogo. {error}"),
            Self::Json(error) => write!(f, "O arquivo de comandos tem JSON inválido. {error}"),
            Self::InvalidCatalog(error) => write!(f, "{error}"),
        }
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::AlreadyOpen | Self::StaleCatalog => None,
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::InvalidCatalog(error) => Some(error),
        }
    }
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl Store {
    pub fn open(directory: &Path) -> Result<Self, StorageError> {
        fs::create_dir_all(directory)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("catalogo.lock"))?;
        lock.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => StorageError::AlreadyOpen,
            TryLockError::Error(error) => StorageError::Io(error),
        })?;
        Ok(Self {
            directory: directory.to_owned(),
            _lock: lock,
            writes: Mutex::new(()),
        })
    }

    pub fn path(&self) -> PathBuf {
        self.directory.join(CATALOG_FILE)
    }

    pub fn load(&self) -> Result<Catalog, StorageError> {
        let bytes = match fs::read(self.path()) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Catalog::default()),
            Err(error) => return Err(error.into()),
        };
        let catalog: Catalog = serde_json::from_slice(&bytes)?;
        catalog.validate().map_err(StorageError::InvalidCatalog)?;
        Ok(catalog)
    }

    pub fn save(&self, catalog: &Catalog) -> Result<(), StorageError> {
        let _write = self.lock_writes()?;
        self.persist(catalog)
    }

    fn lock_writes(&self) -> Result<MutexGuard<'_, ()>, StorageError> {
        self.writes
            .lock()
            .map_err(|_| io::Error::other("A sessão de gravação está indisponível.").into())
    }

    fn persist(&self, catalog: &Catalog) -> Result<(), StorageError> {
        catalog.validate().map_err(StorageError::InvalidCatalog)?;
        let mut file = NamedTempFile::new_in(&self.directory)?;
        serde_json::to_writer_pretty(file.as_file_mut(), catalog)?;
        file.write_all(b"\n")?;
        file.as_file().sync_all()?;
        file.persist(self.path())
            .map_err(|error| StorageError::Io(error.error))?;
        Ok(())
    }

    fn apply(&self, request: SaveRequest) -> Result<Catalog, StorageError> {
        let _write = self.lock_writes()?;
        if self.load()? != request.confirmed {
            return Err(StorageError::StaleCatalog);
        }

        let mut catalog = request.confirmed;
        match request.change {
            CatalogChange::Save { id, title, command } => {
                catalog
                    .save_entry(id, &title, &command)
                    .map_err(StorageError::InvalidCatalog)?;
            }
            CatalogChange::Remove { id } => {
                catalog.remove(id).map_err(StorageError::InvalidCatalog)?;
            }
        }
        self.persist(&catalog)?;
        Ok(catalog)
    }
}

impl CatalogWriter for Store {
    fn write(&self, request: SaveRequest) -> Result<Catalog, String> {
        self.apply(request).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::Barrier, thread};
    use tempfile::tempdir;

    fn save_request(
        confirmed: &Catalog,
        id: Option<u64>,
        title: &str,
        command: &str,
    ) -> SaveRequest {
        SaveRequest {
            confirmed: confirmed.clone(),
            change: CatalogChange::Save {
                id,
                title: title.to_owned(),
                command: command.to_owned(),
            },
        }
    }

    #[test]
    fn first_launch_is_empty_and_edits_survive_reopening() {
        let directory = tempdir().unwrap();
        let store = Store::open(directory.path()).unwrap();
        let catalog = store.load().unwrap();
        assert!(catalog.entries().is_empty());
        let catalog = store
            .write(save_request(
                &catalog,
                None,
                "Emissão 🚀",
                "Get-Item 'com espaço';\r\npwd",
            ))
            .unwrap();
        let id = catalog.entries()[0].id;
        assert_eq!(
            catalog.entries()[0].command,
            "Get-Item 'com espaço';\r\npwd"
        );
        let catalog = store
            .write(save_request(
                &catalog,
                Some(id),
                "Título editado",
                "$x = 'São Paulo'",
            ))
            .unwrap();

        drop(store);
        let store = Store::open(directory.path()).unwrap();
        assert_eq!(store.load().unwrap(), catalog);
        let removed = store
            .write(SaveRequest {
                confirmed: catalog,
                change: CatalogChange::Remove { id },
            })
            .unwrap();
        assert!(removed.entries().is_empty());
        assert_eq!(store.load().unwrap(), removed);
    }

    #[test]
    fn allows_only_one_writer_until_lock_is_released() {
        let directory = tempdir().unwrap();
        let store = Store::open(directory.path()).unwrap();
        assert!(matches!(
            Store::open(directory.path()),
            Err(StorageError::AlreadyOpen)
        ));
        drop(store);
        assert!(Store::open(directory.path()).is_ok());
    }

    #[test]
    fn rejects_competing_writes_based_on_the_same_snapshot() {
        let directory = tempdir().unwrap();
        let store = Store::open(directory.path()).unwrap();
        let barrier = Barrier::new(2);
        let confirmed = Catalog::default();

        let [first, second] = thread::scope(|scope| {
            let first = scope.spawn(|| {
                barrier.wait();
                store.apply(save_request(&confirmed, None, "Primeiro", "Get-Location"))
            });
            let second = scope.spawn(|| {
                barrier.wait();
                store.apply(save_request(&confirmed, None, "Segundo", "Get-ChildItem"))
            });
            [first.join().unwrap(), second.join().unwrap()]
        });

        let winner = match (first, second) {
            (Ok(catalog), Err(StorageError::StaleCatalog))
            | (Err(StorageError::StaleCatalog), Ok(catalog)) => catalog,
            other => panic!("Resultado inesperado de duas gravações concorrentes: {other:?}"),
        };
        assert_eq!(winner.entries().len(), 1);
        assert_eq!(store.load().unwrap(), winner);

        let retried = store
            .write(save_request(
                &winner,
                None,
                "Tentativa seguinte",
                "Get-Date",
            ))
            .unwrap();
        assert_eq!(retried.entries().len(), 2);
        assert_eq!(retried.entries()[1], winner.entries()[0]);
        assert_eq!(store.load().unwrap(), retried);
    }

    #[test]
    fn preserves_a_file_with_invalid_json_or_an_unknown_version() {
        let directory = tempdir().unwrap();
        let store = Store::open(directory.path()).unwrap();
        for bytes in [
            b"{broken".as_slice(),
            br#"{"version":2,"entries":[],"next_id":1}"#,
        ] {
            fs::write(store.path(), bytes).unwrap();
            assert!(store.load().is_err());
            assert!(
                store
                    .write(save_request(
                        &Catalog::default(),
                        None,
                        "Local",
                        "Get-Location"
                    ))
                    .is_err()
            );
            assert_eq!(fs::read(store.path()).unwrap(), bytes);
        }
    }

    #[test]
    fn invalid_edit_does_not_replace_the_confirmed_file() {
        let directory = tempdir().unwrap();
        let store = Store::open(directory.path()).unwrap();
        let catalog = store
            .write(save_request(
                &Catalog::default(),
                None,
                "Local",
                "Get-Location",
            ))
            .unwrap();
        let id = catalog.entries()[0].id;
        let before = fs::read(store.path()).unwrap();

        assert!(
            store
                .write(save_request(
                    &catalog,
                    Some(id),
                    "Comando inválido",
                    "  \r\n"
                ))
                .is_err()
        );
        assert_eq!(fs::read(store.path()).unwrap(), before);
        assert_eq!(store.load().unwrap(), catalog);
    }

    #[test]
    fn failed_replacement_preserves_destination_and_removes_temp_file() {
        let directory = tempdir().unwrap();
        let store = Store::open(directory.path()).unwrap();
        fs::create_dir(store.path()).unwrap();
        let previous = store.path().join("anterior.txt");
        fs::write(&previous, "dados anteriores").unwrap();
        assert!(store.save(&Catalog::default()).is_err());
        assert_eq!(fs::read_to_string(previous).unwrap(), "dados anteriores");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
    }

    #[cfg(windows)]
    #[test]
    fn failed_disk_replacement_keeps_entry_and_allows_retry_after_unlocking() {
        use std::os::windows::fs::OpenOptionsExt;

        const FILE_SHARE_READ: u32 = 1;

        let directory = tempdir().unwrap();
        let store = Store::open(directory.path()).unwrap();
        let initial = store
            .write(save_request(
                &Catalog::default(),
                None,
                "Local",
                "Get-Location",
            ))
            .unwrap();
        let blocked = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(store.path())
            .unwrap();
        let remove = SaveRequest {
            confirmed: initial.clone(),
            change: CatalogChange::Remove {
                id: initial.entries()[0].id,
            },
        };

        let bytes = fs::read(store.path()).unwrap();
        assert!(matches!(
            store.apply(remove.clone()),
            Err(StorageError::Io(_))
        ));
        assert_eq!(fs::read(store.path()).unwrap(), bytes);
        assert_eq!(store.load().unwrap(), initial);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);

        drop(blocked);
        let removed = store.write(remove).unwrap();
        assert!(removed.entries().is_empty());
        assert_eq!(store.load().unwrap(), removed);
    }
}
