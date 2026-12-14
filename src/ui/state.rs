use orbita_terminal::{
    catalog::{Catalog, Entry, matching_indices, search_keys},
    contracts::{CatalogChange, DispatchError, DispatchRequest, SaveRequest},
};
use std::collections::HashSet;

pub(super) enum Dialog {
    Editor {
        id: Option<u64>,
        title: String,
        command: String,
    },
    Delete {
        id: u64,
        title: String,
    },
}

pub enum Action {
    Save(SaveRequest),
    Execute(DispatchRequest),
    Hide,
}

pub(super) struct Notice {
    pub message: String,
    pub error: bool,
}

pub struct Screen {
    pub(super) catalog: Catalog,
    pub(super) query: String,
    pub(super) matches: Vec<usize>,
    keys: Vec<String>,
    pub(super) dialog: Option<Dialog>,
    pub(super) dialog_error: Option<String>,
    pub(super) focus_search: bool,
    pub(super) focus_dialog: bool,
    pub(super) saving: bool,
    pub(super) pending_launches: HashSet<u64>,
    pub(super) notice: Option<Notice>,
}

impl Screen {
    pub fn new(catalog: Catalog) -> Self {
        let keys = search_keys(&catalog);
        let matches = matching_indices(&keys, "");
        Self {
            catalog,
            query: String::new(),
            matches,
            keys,
            dialog: None,
            dialog_error: None,
            focus_search: true,
            focus_dialog: false,
            saving: false,
            pending_launches: HashSet::new(),
            notice: None,
        }
    }

    pub fn focus_on_open(&mut self) {
        self.focus_search = self.dialog.is_none();
    }

    pub fn is_saving(&self) -> bool {
        self.saving
    }

    pub(super) fn update_matches(&mut self) {
        self.matches = matching_indices(&self.keys, &self.query);
    }

    pub(super) fn new_command(&mut self) {
        self.open_dialog(Dialog::Editor {
            id: None,
            title: String::new(),
            command: String::new(),
        });
    }

    pub(super) fn edit(&mut self, id: u64) {
        if let Some(entry) = self.catalog.get(id) {
            self.open_dialog(Dialog::Editor {
                id: Some(id),
                title: entry.title.clone(),
                command: entry.command.clone(),
            });
        }
    }

    pub(super) fn delete(&mut self, id: u64) {
        if let Some(entry) = self.catalog.get(id) {
            self.open_dialog(Dialog::Delete {
                id,
                title: entry.title.clone(),
            });
        }
    }

    fn open_dialog(&mut self, dialog: Dialog) {
        self.dialog = Some(dialog);
        self.dialog_error = None;
        self.focus_dialog = true;
    }

    pub(super) fn close_dialog(&mut self) {
        self.dialog = None;
        self.dialog_error = None;
        self.focus_search = true;
    }

    pub(super) fn save_dialog(&mut self) -> Option<Action> {
        if self.saving {
            return None;
        }
        let change = match self.dialog.as_ref()? {
            Dialog::Editor { id, title, command } => CatalogChange::Save {
                id: *id,
                title: title.clone(),
                command: command.clone(),
            },
            Dialog::Delete { id, .. } => CatalogChange::Remove { id: *id },
        };
        self.dialog_error = None;
        self.saving = true;
        Some(Action::Save(SaveRequest {
            confirmed: self.catalog.clone(),
            change,
        }))
    }

    pub fn saved(&mut self, result: Result<Catalog, String>) -> bool {
        self.saving = false;
        match result {
            Ok(catalog) => {
                let removing = matches!(self.dialog, Some(Dialog::Delete { .. }));
                self.catalog = catalog;
                self.keys = search_keys(&self.catalog);
                self.update_matches();
                self.notice = Some(Notice {
                    message: if removing {
                        "Comando excluído."
                    } else {
                        "Comando salvo."
                    }
                    .into(),
                    error: false,
                });
                self.close_dialog();
                true
            }
            Err(error) => {
                self.dialog_error = Some(error);
                false
            }
        }
    }

    pub(super) fn execute(&mut self, id: u64) -> Option<Action> {
        let Entry { title, command, .. } = self.catalog.get(id)?;
        if !self.pending_launches.insert(id) {
            return None;
        }
        Some(Action::Execute(DispatchRequest {
            id,
            title: title.clone(),
            command: command.clone(),
        }))
    }

    pub fn executed(&mut self, id: u64, result: Result<(), DispatchError>) {
        self.pending_launches.remove(&id);
        self.notice = Some(match result {
            Ok(()) => Notice {
                message: "Solicitação enviada ao Windows Terminal.".into(),
                error: false,
            },
            Err(error) => Notice {
                message: error.to_string(),
                error: true,
            },
        });
    }
}
