mod icons;
mod state;
pub mod theme;

pub use state::{Action, Screen};

use eframe::egui::{
    self, Align, Button, Context, Frame, Id, Key, Label, Layout, Margin, Modifiers, RichText,
    Sense, Stroke, TextEdit, TextStyle, Ui, vec2,
};
use icons::Icon;
use orbita_terminal::catalog::Entry;
use state::{Dialog, Notice};
use theme::{ACCENT, BACKGROUND, BORDER, ERROR, SUBTLE, SUCCESS, SURFACE, TEXT};

const ROW_HEIGHT: f32 = 70.0;
const PADDING: i8 = 26;

enum RowAction {
    Execute(u64),
    Edit(u64),
    Delete(u64),
}

impl Screen {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        logo: &egui::TextureHandle,
        hotkey_available: bool,
    ) -> Option<Action> {
        let ctx = ui.ctx().clone();
        let mut action = None;
        if self.dialog.is_none() {
            if ctx.input_mut(|input| input.consume_key(Modifiers::CTRL, Key::F)) {
                self.focus_search = true;
            }
            if !self.saving && ctx.input_mut(|input| input.consume_key(Modifiers::CTRL, Key::N)) {
                self.new_command();
            }
        }

        egui::Panel::bottom("orbita_footer")
            .frame(
                Frame::new()
                    .fill(BACKGROUND)
                    .inner_margin(Margin::symmetric(PADDING, 12)),
            )
            .show(ui, |ui| {
                let can_focus = self.dialog.is_none();
                ui.add_enabled_ui(can_focus, |ui| {
                    if footer(ui, hotkey_available) {
                        action = Some(Action::Hide);
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(BACKGROUND)
                    .inner_margin(Margin::symmetric(PADDING, 20)),
            )
            .show(ui, |ui| {
                ui.add_enabled_ui(self.dialog.is_none(), |ui| {
                    if header(ui, logo, !self.saving) {
                        self.new_command();
                    }
                    ui.add_space(17.0);
                    self.search(ui);
                    ui.add_space(14.0);
                    self.collection_heading(ui);
                    if let Some(notice) = &self.notice {
                        status(ui, notice);
                    }
                    let item_action = self.list(ui);
                    match item_action {
                        Some(RowAction::Execute(id)) => action = self.execute(id),
                        Some(RowAction::Edit(id)) => self.edit(id),
                        Some(RowAction::Delete(id)) => self.delete(id),
                        None => {}
                    }
                });
            });

        if let Some(dialog_action) = self.show_dialog(&ctx) {
            return Some(dialog_action);
        }
        action
    }

    fn search(&mut self, ui: &mut Ui) {
        theme::card()
            .inner_margin(Margin::symmetric(11, 5))
            .show(ui, |ui| {
                layout_row(ui, 34.0, |ui| {
                    let (icon, _) = ui.allocate_exact_size(vec2(23.0, 31.0), Sense::hover());
                    theme::search_mark(ui.painter(), icon);
                    let width = (ui.available_width() - 62.0).max(1.0);
                    let field = ui.add_sized(
                        [width, 31.0],
                        TextEdit::singleline(&mut self.query)
                            .id(Id::unique("orbita_search"))
                            .hint_text("Pesquisar comandos")
                            .frame(Frame::NONE)
                            .align(egui::Align2::LEFT_CENTER)
                            .margin(Margin::symmetric(5, 0)),
                    );
                    field.ctx.accesskit_node_builder(field.id, |node| {
                        node.set_label("Pesquisar comandos")
                    });
                    if std::mem::take(&mut self.focus_search) && self.dialog.is_none() {
                        field.request_focus();
                    }
                    if field.changed() {
                        self.update_matches();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.query.is_empty() {
                            theme::pill(ui, "Ctrl + F");
                        } else if icons::button(ui, Icon::Clear, "Limpar", true).clicked() {
                            self.query.clear();
                            self.update_matches();
                            field.request_focus();
                        }
                    });
                });
            });
    }

    fn collection_heading(&self, ui: &mut Ui) {
        layout_row(ui, 27.0, |ui| {
            ui.label(theme::heading("Comandos", 18.0));
            let count = self.matches.len();
            let count_label = if count == 1 {
                "1 comando".into()
            } else {
                format!("{count} comandos")
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(theme::muted(count_label));
            });
        });
    }

    fn list(&self, ui: &mut Ui) -> Option<RowAction> {
        if self.matches.is_empty() {
            let (title, details) = if self.query.is_empty() {
                (
                    "Nenhum comando salvo",
                    "Clique em Novo comando para adicionar seu primeiro atalho.",
                )
            } else {
                (
                    "Nenhum comando encontrado",
                    "Tente outro termo de busca ou limpe o campo de pesquisa.",
                )
            };
            theme::card().inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_min_size(vec2(ui.available_width(), 137.0));
                ui.vertical_centered(|ui| {
                    ui.add_space(15.0);
                    tile(ui, 34.0);
                    ui.add_space(3.0);
                    ui.label(theme::heading(title, 17.0));
                    ui.label(theme::muted(details));
                });
            });
            return None;
        }

        let mut action = None;
        egui::ScrollArea::vertical()
            .id_salt("orbita_catalog")
            .auto_shrink([false, false])
            .show_rows(ui, ROW_HEIGHT, self.matches.len(), |ui, rows| {
                for position in rows {
                    let entry = &self.catalog.entries()[self.matches[position]];
                    if let Some(row_action) = ui
                        .push_id(entry.id, |ui| {
                            command_row(
                                ui,
                                entry,
                                self.saving,
                                self.pending_launches.contains(&entry.id),
                            )
                        })
                        .inner
                    {
                        action = Some(row_action);
                    }
                }
            });
        action
    }

    fn show_dialog(&mut self, ctx: &Context) -> Option<Action> {
        let dialog = self.dialog.as_mut()?;
        let width = (ctx.content_rect().width() - 68.0).clamp(260.0, 492.0);
        let focus = std::mem::take(&mut self.focus_dialog);
        let saving = self.saving;
        let error = self.dialog_error.as_deref();
        let modal = egui::Modal::new(Id::unique("orbita_dialog"))
            .frame(theme::card().inner_margin(Margin::same(22)))
            .backdrop_color(egui::Color32::from_black_alpha(152))
            .show(ctx, |ui| {
                ui.set_width(width);
                match dialog {
                    Dialog::Editor { id, title, command } => {
                        editor(ui, id.is_some(), title, command, focus, saving, error)
                    }
                    Dialog::Delete { title, .. } => confirm_delete(ui, title, focus, saving, error),
                }
            });
        let escape = !saving
            && modal.is_top_modal
            && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        let keyboard_save = !saving
            && matches!(dialog, Dialog::Editor { .. })
            && ctx.input_mut(|input| input.consume_key(Modifiers::CTRL, Key::Enter));
        match modal.inner {
            DialogAction::Close => self.close_dialog(),
            DialogAction::Save => return self.save_dialog(),
            DialogAction::None if escape => self.close_dialog(),
            DialogAction::None if keyboard_save => return self.save_dialog(),
            DialogAction::None => {}
        }
        None
    }
}

fn header(ui: &mut Ui, logo: &egui::TextureHandle, can_add: bool) -> bool {
    let mut create = false;
    layout_row(ui, 58.0, |ui| {
        ui.add(egui::Image::new((logo.id(), vec2(54.0, 54.0))));
        ui.add_space(2.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(theme::heading("Órbita", 32.0));
            ui.label(theme::muted("Seus atalhos para o Windows Terminal"));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            create = ui
                .add_enabled(
                    can_add,
                    theme::primary("Novo comando").min_size(vec2(135.0, 37.0)),
                )
                .on_hover_text("Novo comando (Ctrl + N)")
                .clicked();
        });
    });
    create
}

fn footer(ui: &mut Ui, hotkey_available: bool) -> bool {
    let mut hide = false;
    layout_row(ui, 37.0, |ui| {
        if hotkey_available {
            ui.label(theme::muted("Mostrar ou recolher"));
            theme::pill(ui, "Ctrl + Alt + Shift + F10");
        } else {
            ui.label(theme::muted("Atalho global indisponível").color(ERROR))
                .on_hover_text("Abra o Órbita pelo ícone da bandeja.");
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            hide = icons::button(ui, Icon::Tray, "Recolher", true).clicked();
        });
    });
    hide
}

fn status(ui: &mut Ui, notice: &Notice) {
    let color = if notice.error { ERROR } else { SUCCESS };
    Frame::new()
        .fill(SUBTLE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Label::new(RichText::new(&notice.message).size(13.0).color(color)).truncate())
                .on_hover_text(&notice.message);
        });
}

fn layout_row<R>(ui: &mut Ui, height: f32, contents: impl FnOnce(&mut Ui) -> R) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), height),
        Layout::left_to_right(Align::Center),
        contents,
    );
}

fn tile(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui.painter()
        .rect_filled(rect, 9.0, egui::Color32::from_rgb(42, 36, 62));
    theme::terminal_mark(ui.painter(), rect, ACCENT);
}

fn command_row(ui: &mut Ui, entry: &Entry, saving: bool, launched: bool) -> Option<RowAction> {
    theme::card()
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            let mut action = None;
            layout_row(ui, ROW_HEIGHT - 18.0, |ui| {
                ui.spacing_mut().item_spacing.x = icons::BUTTON_GAP;
                tile(ui, 36.0);
                ui.add_space(3.0);
                let preview_width =
                    (ui.available_width() - icons::ROW_ACTIONS_WIDTH - icons::BUTTON_GAP).max(1.0);
                ui.allocate_ui_with_layout(
                    vec2(preview_width, 40.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_max_width(preview_width);
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.add(Label::new(theme::heading(&entry.title, 16.0)).truncate())
                            .on_hover_text(&entry.title);
                        let first_line = entry
                            .command
                            .lines()
                            .find(|line| !line.trim().is_empty())
                            .unwrap_or_default()
                            .trim();
                        ui.add(
                            Label::new(theme::muted(first_line).monospace().size(13.0)).truncate(),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (icon, label) = if launched {
                        (Icon::Sending, "Enviando…")
                    } else {
                        (Icon::Execute, "Executar")
                    };
                    if icons::button(ui, icon, label, !launched).clicked() {
                        action = Some(RowAction::Execute(entry.id));
                    }
                    if icons::button(ui, Icon::Delete, "Excluir", !saving).clicked() {
                        action = Some(RowAction::Delete(entry.id));
                    }
                    if icons::button(ui, Icon::Edit, "Editar", !saving).clicked() {
                        action = Some(RowAction::Edit(entry.id));
                    }
                });
            });
            action
        })
        .inner
}

enum DialogAction {
    None,
    Close,
    Save,
}

fn editor(
    ui: &mut Ui,
    editing: bool,
    title: &mut String,
    command: &mut String,
    focus: bool,
    saving: bool,
    error: Option<&str>,
) -> DialogAction {
    ui.label(theme::heading(
        if editing {
            "Editar comando"
        } else {
            "Novo comando"
        },
        25.0,
    ));
    ui.add_space(5.0);
    ui.add_enabled_ui(!saving, |ui| {
        let title_label = ui.label(theme::heading("Título", 14.0));
        let width = ui.available_width();
        let title = ui
            .add_sized(
                [width, 38.0],
                TextEdit::singleline(title).margin(Margin::symmetric(11, 9)),
            )
            .labelled_by(title_label.id);
        if focus {
            title.request_focus();
        }

        ui.add_space(5.0);
        let command_label = ui.label(theme::heading("Comando PowerShell", 14.0));
        let editor = egui::ScrollArea::vertical()
            .id_salt("orbita_command_input")
            .max_height((ui.ctx().content_rect().height() - 285.0).clamp(68.0, 154.0))
            .show(ui, |ui| {
                ui.add(
                    TextEdit::multiline(command)
                        .font(TextStyle::Monospace)
                        .text_color(TEXT)
                        .desired_width(f32::INFINITY)
                        .desired_rows(5)
                        .margin(Margin::symmetric(11, 10)),
                )
            })
            .inner;
        editor.labelled_by(command_label.id);
    });
    dialog_error(ui, error);
    ui.add_space(5.0);
    dialog_actions(ui, theme::primary("Salvar"), saving, false)
}

fn confirm_delete(
    ui: &mut Ui,
    title: &str,
    focus: bool,
    saving: bool,
    error: Option<&str>,
) -> DialogAction {
    ui.label(theme::heading("Excluir comando?", 25.0));
    ui.label(
        RichText::new(format!("“{title}” será removido do catálogo."))
            .size(15.0)
            .color(TEXT),
    );
    dialog_error(ui, error);
    ui.add_space(6.0);
    dialog_actions(ui, theme::danger("Excluir"), saving, focus)
}

fn dialog_error(ui: &mut Ui, error: Option<&str>) {
    if let Some(error) = error {
        ui.label(RichText::new(error).size(13.0).color(ERROR));
    }
}

fn dialog_actions(
    ui: &mut Ui,
    commit: Button<'_>,
    saving: bool,
    focus_cancel: bool,
) -> DialogAction {
    let mut action = DialogAction::None;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if saving {
            ui.label(theme::muted("Gravando…"));
            return;
        }
        if ui.add(commit.min_size(vec2(102.0, 35.0))).clicked() {
            action = DialogAction::Save;
        }
        let cancel = ui.add(Button::new("Cancelar").min_size(vec2(89.0, 35.0)));
        if focus_cancel {
            cancel.request_focus();
        }
        if cancel.clicked() {
            action = DialogAction::Close;
        }
    });
    action
}

pub fn load_logo(ctx: &Context, logo: &egui::IconData) -> egui::TextureHandle {
    let size = [logo.width as usize, logo.height as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, &logo.rgba);
    ctx.load_texture("orbita-logo", image, egui::TextureOptions::LINEAR)
}

pub fn full_background() -> [f32; 4] {
    egui::Rgba::from(SURFACE).to_array()
}

#[cfg(test)]
mod tests;
