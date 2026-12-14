use crate::catalog::Catalog;
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatchRequest {
    pub id: u64,
    pub title: String,
    pub command: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum TerminalTarget {
    #[default]
    Recent,
    Named(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DispatchError {
    MissingDependency {
        executable: &'static str,
        searched: String,
    },
    Failed(String),
}

impl fmt::Display for DispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingDependency {
                executable,
                searched,
            } => {
                write!(
                    f,
                    "{executable} não encontrado. Locais consultados: {searched}."
                )
            }
            Self::Failed(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for DispatchError {}

pub trait Dispatcher: Send + Sync + 'static {
    fn dispatch(&self, request: &DispatchRequest) -> Result<(), DispatchError>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CatalogChange {
    Save {
        id: Option<u64>,
        title: String,
        command: String,
    },
    Remove {
        id: u64,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SaveRequest {
    pub confirmed: Catalog,
    pub change: CatalogChange,
}

pub trait CatalogWriter: Send + Sync + 'static {
    fn write(&self, request: SaveRequest) -> Result<Catalog, String>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostEvent {
    Show,
    Toggle,
    Hide,
    Quit,
}
