use super::admin_view::{render_admin_panel, AdminPanelState};
use super::app::PollutionApp;
use eframe::egui;

pub enum ActiveDialog {
    None,
    SourceForm {
        edit_id: Option<i32>,
        name: String,
        address: String,
    },
    ConfirmDeleteSource {
        id: i32,
        name: String,
    },
    EmissionForm {
        edit_id: Option<i32>,
        source_id: i32,
        text: String,
        count: f64,
        date: String,
    },
    ConfirmDeleteEmission {
        id: i32,
        text: String,
        count: f64,
    },
    SumMessage {
        source_name: String,
        total: f64,
    },
    Admin(AdminPanelState),
}

pub fn render_dialogs(app: &mut PollutionApp, ctx: &egui::Context, actor: &str) {
    let mut close_dialog = false;
    let mut need_reload_all = false;
    let mut reload_emissions_for: Option<i32> = None;

    match &mut app.dialog {
        ActiveDialog::None => {}
        ActiveDialog::SourceForm { edit_id, name, address } => {
            let title = if edit_id.is_some() { "Редактировать источник" } else { "Добавить источник" };
            egui::Window::new(title).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Название:");
                    ui.text_edit_singleline(name);
                });
                ui.horizontal(|ui| {
                    ui.label("Адрес:    ");
                    ui.text_edit_singleline(address);
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Сохранить").clicked() && !name.trim().is_empty() {
                        if let Some(id) = edit_id {
                            app.repo.update_source(actor, *id, name, address);
                        } else {
                            app.repo.add_source(actor, name, address);
                        }
                        need_reload_all = true;
                        close_dialog = true;
                    }
                    if ui.button("Отмена").clicked() {
                        close_dialog = true;
                    }
                });
            });
        }
        ActiveDialog::ConfirmDeleteSource { id, name } => {
            egui::Window::new("Подтверждение").collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(format!("Удалить источник «{}» и все связанные выбросы?", name));
                ui.horizontal(|ui| {
                    if ui.button("Да").clicked() {
                        app.repo.delete_source(actor, *id, name);
                        need_reload_all = true;
                        close_dialog = true;
                    }
                    if ui.button("Нет").clicked() {
                        close_dialog = true;
                    }
                });
            });
        }
        ActiveDialog::EmissionForm { edit_id, source_id, text, count, date } => {
            let title = if edit_id.is_some() { "Редактировать выброс" } else { "Добавить выброс" };
            egui::Window::new(title).collapsible(false).resizable(false).show(ctx, |ui| {
                let current_src_name = app
                    .sources
                    .iter()
                    .find(|s| s.id_source == *source_id)
                    .map(|s| s.name.as_str())
                    .unwrap_or("");

                egui::ComboBox::from_label("Источник")
                    .selected_text(current_src_name)
                    .show_ui(ui, |ui| {
                        for s in &app.sources {
                            ui.selectable_value(source_id, s.id_source, &s.name);
                        }
                    });

                ui.horizontal(|ui| {
                    ui.label("Вещество:");
                    ui.text_edit_singleline(text);
                });
                ui.horizontal(|ui| {
                    ui.label("Количество (т):");
                    ui.add(egui::DragValue::new(count).range(0.01..=100000.0).speed(0.5));
                });
                ui.horizontal(|ui| {
                    ui.label("Дата:");
                    ui.text_edit_singleline(date);
                });

                ui.horizontal(|ui| {
                    if ui.button("Сохранить").clicked() {
                        if let Some(id) = edit_id {
                            app.repo.update_emission(actor, *id, *source_id, text, *count, date);
                        } else {
                            app.repo.add_emission(actor, *source_id, text, *count, date);
                        }
                        reload_emissions_for = Some(*source_id);
                        close_dialog = true;
                    }
                    if ui.button("Отмена").clicked() {
                        close_dialog = true;
                    }
                });
            });
        }
        ActiveDialog::ConfirmDeleteEmission { id, text, count } => {
            egui::Window::new("Подтверждение").collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(format!("Удалить запись о выбросе «{}» ({:.2} т.)?", text, count));
                ui.horizontal(|ui| {
                    if ui.button("Да").clicked() {
                        app.repo.delete_emission(actor, *id, text, *count);
                        reload_emissions_for = app.selected_source_id;
                        close_dialog = true;
                    }
                    if ui.button("Нет").clicked() {
                        close_dialog = true;
                    }
                });
            });
        }
        ActiveDialog::SumMessage { source_name, total } => {
            egui::Window::new("Результат расчета").collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(format!("Предприятие: {}", source_name));
                ui.label(format!("Суммарный объем выбросов: {:.2} т.", total));
                if ui.button("ОК").clicked() {
                    close_dialog = true;
                }
            });
        }
        ActiveDialog::Admin(state) => {
            if render_admin_panel(state, &app.repo, ctx, actor) {
                close_dialog = true;
            }
        }
    }

    if need_reload_all {
        app.reload_all();
    } else if let Some(sid) = reload_emissions_for {
        app.selected_source_id = Some(sid);
        app.emissions = app.repo.get_emissions(Some(sid));
    }

    if close_dialog {
        app.dialog = ActiveDialog::None;
    }
}