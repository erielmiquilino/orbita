use super::{Action, Screen, load_logo, theme};
use eframe::egui::{self, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use orbita_terminal::{
    catalog::Catalog,
    contracts::{CatalogChange, DispatchError, DispatchRequest, Dispatcher, SaveRequest},
};
use std::sync::{Arc, Mutex};

struct Fixture {
    screen: Screen,
    logo: Option<egui::TextureHandle>,
    launches: RecordingDispatcher,
    saves: Vec<SaveRequest>,
}

#[derive(Clone, Default)]
struct RecordingDispatcher(Arc<Mutex<Vec<DispatchRequest>>>);

impl Dispatcher for RecordingDispatcher {
    fn dispatch(&self, request: &DispatchRequest) -> Result<(), DispatchError> {
        self.0.lock().unwrap().push(request.clone());
        Ok(())
    }
}

fn harness(catalog: Catalog) -> Harness<'static, Fixture> {
    Harness::builder()
        .with_size([680.0, 460.0])
        .with_pixels_per_point(1.25)
        .with_max_steps(15)
        .with_context_setup(theme::configure)
        .build_ui_state(
            |ui, fixture| {
                let logo = fixture
                    .logo
                    .get_or_insert_with(|| load_logo(ui.ctx(), &theme::icon()));
                match fixture.screen.show(ui, logo, true) {
                    Some(Action::Execute(request)) => fixture.launches.dispatch(&request).unwrap(),
                    Some(Action::Save(request)) => fixture.saves.push(request),
                    _ => {}
                }
            },
            Fixture {
                screen: Screen::new(catalog),
                logo: None,
                launches: RecordingDispatcher::default(),
                saves: Vec::new(),
            },
        )
}

#[test]
fn mouse_and_keyboard_deliver_the_exact_command_and_guard_pending_requests() {
    let mut catalog = Catalog::default();
    let command = "cd 'C:\\Ação'; Write-Output \"a && b\"\nGet-Location";
    let id = catalog.save_entry(None, "Rotina", command).unwrap();
    let expected = DispatchRequest {
        id,
        title: "Rotina".into(),
        command: command.into(),
    };
    let mut ui = harness(catalog);
    ui.get_by_label("Executar").click();
    ui.run();
    let recorder = ui.state().launches.clone();
    assert_eq!(
        recorder.0.lock().unwrap().as_slice(),
        std::slice::from_ref(&expected)
    );
    assert!(ui.query_by_label("Executar").is_none());

    ui.get_by_label("Enviando…").click();
    ui.run();
    assert_eq!(recorder.0.lock().unwrap().len(), 1);

    ui.state_mut().screen.executed(id, Ok(()));
    ui.run();
    ui.get_by_label("Executar").focus();
    ui.run();
    assert!(ui.get_by_label("Executar").is_focused());
    ui.key_press(Key::Enter);
    ui.run();
    assert_eq!(*recorder.0.lock().unwrap(), [expected.clone(), expected]);
}

#[test]
fn search_matches_accented_titles_and_command_bodies_on_the_actual_screen() {
    let mut catalog = Catalog::default();
    catalog.save_entry(None, "São Paulo", "Get-Date").unwrap();
    catalog
        .save_entry(None, "Verificação", "Write-Output 'terminal'")
        .unwrap();
    let mut ui = harness(catalog);

    let search = ui.get_by_label("Pesquisar comandos");
    search.focus();
    search.type_text("VERIFICACAO terminal");
    ui.run();
    assert!(ui.query_by_label("São Paulo").is_none());
    assert!(ui.query_by_label("Verificação").is_some());

    ui.get_by_label("Limpar").click();
    ui.run();
    assert!(ui.query_by_label("São Paulo").is_some());
    assert!(ui.query_by_label("Verificação").is_some());
}

#[test]
fn editor_keeps_typed_text_and_confirmed_catalog_on_write_failure() {
    let mut ui = harness(Catalog::default());
    assert!(ui.query_by_label("Nenhum comando salvo").is_some());
    ui.get_by_label("Novo comando").click();
    ui.run();

    let title = ui.get_by_role_and_label(Role::TextInput, "Título");
    title.focus();
    title.type_text("Auditoria");
    ui.run();
    let command = "Write-Output 'ação'; Get-Location";
    let editor = ui.get_by_role_and_label(Role::MultilineTextInput, "Comando PowerShell");
    editor.focus();
    editor.type_text(command);
    ui.run();
    ui.get_by_label("Salvar").click();
    ui.run();

    assert!(ui.state().screen.is_saving());
    assert!(ui.state().screen.catalog.entries().is_empty());
    assert_eq!(ui.state().saves.len(), 1);
    let first = ui.state().saves[0].clone();
    assert_eq!(
        first.change,
        CatalogChange::Save {
            id: None,
            title: "Auditoria".into(),
            command: command.into()
        },
    );
    assert!(ui.query_by_label("Gravando…").is_some());

    ui.state_mut()
        .screen
        .saved(Err("Falha temporária de disco.".into()));
    ui.run();
    assert!(ui.query_by_label("Falha temporária de disco.").is_some());
    assert_eq!(
        ui.get_by_role_and_label(Role::TextInput, "Título")
            .value()
            .as_deref(),
        Some("Auditoria")
    );
    ui.get_by_label("Salvar").click();
    ui.run();
    assert_eq!(ui.state().saves, [first.clone(), first]);

    let mut saved = Catalog::default();
    saved.save_entry(None, "Auditoria", command).unwrap();
    ui.state_mut().screen.saved(Ok(saved));
    ui.run();
    assert!(ui.query_by_label("Auditoria").is_some());
    assert!(ui.query_by_label("Comando salvo.").is_some());
}

#[test]
fn deleting_requires_confirmation_and_retains_the_item_on_failure() {
    let mut catalog = Catalog::default();
    let id = catalog.save_entry(None, "Auditoria", "Get-Date").unwrap();
    let mut ui = harness(catalog);
    ui.get_by_label("Excluir").click();
    ui.run();
    assert!(ui.query_by_label("Excluir comando?").is_some());
    assert!(ui.state().saves.is_empty());

    ui.key_press(Key::Escape);
    ui.run();
    assert!(ui.query_by_label("Excluir comando?").is_none());

    ui.get_by_label("Excluir").click();
    ui.run();
    let confirm = ui.get_all_by_label("Excluir");
    confirm.last().unwrap().click();
    ui.run();
    assert_eq!(ui.state().saves[0].change, CatalogChange::Remove { id });
    ui.state_mut().screen.saved(Err("Falha ao excluir.".into()));
    ui.run();
    assert!(ui.state().screen.catalog.get(id).is_some());
    assert!(ui.query_by_label("Falha ao excluir.").is_some());
}

#[test]
fn dependency_failure_leaves_the_catalog_editable_and_allows_retry() {
    let mut catalog = Catalog::default();
    let id = catalog.save_entry(None, "Auditoria", "Get-Date").unwrap();
    let mut ui = harness(catalog);
    ui.get_by_label("Executar").click_accesskit();
    ui.run();
    ui.state_mut().screen.executed(
        id,
        Err(DispatchError::MissingDependency {
            executable: "pwsh.exe",
            searched: "PATH".into(),
        }),
    );
    ui.run();
    assert!(
        ui.query_by_label_contains("pwsh.exe não encontrado")
            .is_some()
    );
    assert!(ui.query_by_label("Novo comando").is_some());
    ui.get_by_label("Executar").click();
    ui.run();
    assert_eq!(ui.state().launches.0.lock().unwrap().len(), 2);

    ui.key_press_modifiers(Modifiers::CTRL, Key::N);
    ui.run();
    assert!(
        ui.query_by_role_and_label(Role::TextInput, "Título")
            .is_some()
    );
}

#[test]
fn editing_targets_the_selected_id_when_two_titles_match() {
    let mut catalog = Catalog::default();
    let older = catalog.save_entry(None, "Rotina", "Get-Date").unwrap();
    let newest = catalog.save_entry(None, "Rotina", "Get-Location").unwrap();
    let mut ui = harness(catalog);
    ui.set_size(egui::vec2(570.0, 400.0));
    ui.run();

    let edit = ui.get_all_by_label("Editar").collect::<Vec<_>>();
    assert_eq!(edit.len(), 2);
    edit[0].click();
    ui.run();
    assert!(ui.query_by_label("Editar comando").is_some());
    let editor = ui.get_by_role_and_label(Role::MultilineTextInput, "Comando PowerShell");
    assert_eq!(editor.value().as_deref(), Some("Get-Location"));
    editor.focus();
    ui.run();
    ui.key_press_modifiers(Modifiers::CTRL | Modifiers::COMMAND, Key::A);
    ui.run();
    ui.get_by_role_and_label(Role::MultilineTextInput, "Comando PowerShell")
        .type_text("Get-Process");
    ui.run();
    ui.get_by_label("Salvar").click();
    ui.run();

    let request = &ui.state().saves[0];
    assert!(request.confirmed.get(older).is_some());
    assert_eq!(
        request.change,
        CatalogChange::Save {
            id: Some(newest),
            title: "Rotina".into(),
            command: "Get-Process".into()
        },
    );
}

#[test]
fn no_results_keeps_search_and_creation_available() {
    let mut catalog = Catalog::default();
    catalog.save_entry(None, "Auditoria", "Get-Date").unwrap();
    let mut ui = harness(catalog);
    ui.get_by_label("Pesquisar comandos").focus();
    ui.get_by_label("Pesquisar comandos")
        .type_text("inexistente");
    ui.run();
    assert!(ui.query_by_label("Nenhum comando encontrado").is_some());
    assert!(ui.query_by_label("Executar").is_none());
    assert!(ui.query_by_label("Novo comando").is_some());
    ui.get_by_label("Limpar").click();
    ui.run();
    assert!(ui.query_by_label("Executar").is_some());
}

#[test]
fn paste_works_in_search_title_and_multiline_command() {
    let mut catalog = Catalog::default();
    catalog.save_entry(None, "Emissão", "Get-Date").unwrap();
    catalog
        .save_entry(None, "Publicação", "Get-Location")
        .unwrap();

    let mut ui = harness(catalog);
    ui.get_by_label("Pesquisar comandos").focus();
    ui.run();
    ui.event(egui::Event::Paste("emissao".into()));
    ui.run();
    assert!(ui.query_by_label("Emissão").is_some());
    assert!(ui.query_by_label("Publicação").is_none());

    ui.get_by_label("Novo comando").click();
    ui.run();
    let title = "Conferência";
    ui.get_by_role_and_label(Role::TextInput, "Título").focus();
    ui.run();
    ui.event(egui::Event::Paste(title.into()));
    ui.run();

    let command = "Write-Output 'ação'\nGet-Location";
    ui.get_by_role_and_label(Role::MultilineTextInput, "Comando PowerShell")
        .focus();
    ui.run();
    ui.event(egui::Event::Paste(command.into()));
    ui.run();
    ui.get_by_label("Salvar").click();
    ui.run();

    assert_eq!(
        ui.state().saves[0].change,
        CatalogChange::Save {
            id: None,
            title: title.into(),
            command: command.into(),
        },
    );
}
