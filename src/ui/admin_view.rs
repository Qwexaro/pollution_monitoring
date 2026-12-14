use crate::data::Repository;
use crate::domain::models::{AuditLog, Role, User};
use crate::domain::security::wipe_secret;
use eframe::egui;

pub struct AdminPanelState {
    tab: usize,
    cached_users: Vec<User>,
    cached_logs: Vec<AuditLog>,
    unique_logins: Vec<String>,
    new_login: String,
    new_pass: String,
    new_role: Role,
    selected_user_idx: Option<usize>,
    reset_pass_target: Option<User>,
    reset_pass_val: String,
    audit_filter: String,
    status_msg: String,
}

impl AdminPanelState {
    pub fn new(repo: &Repository) -> Self {
        let mut state = Self {
            tab: 0,
            cached_users: Vec::new(),
            cached_logs: Vec::new(),
            unique_logins: Vec::new(),
            new_login: String::new(),
            new_pass: String::new(),
            new_role: Role::User,
            selected_user_idx: None,
            reset_pass_target: None,
            reset_pass_val: String::new(),
            audit_filter: "Все пользователи".into(),
            status_msg: String::new(),
        };
        state.refresh_users(repo);
        state.refresh_audit(repo);
        state
    }

    fn refresh_users(&mut self, repo: &Repository) {
        self.cached_users = repo.get_users();
    }

    fn refresh_audit(&mut self, repo: &Repository) {
        let all = repo.get_audit_logs(None);
        self.unique_logins.clear();
        self.unique_logins.push("Все пользователи".into());
        for log in &all {
            if !self.unique_logins.contains(&log.username) {
                self.unique_logins.push(log.username.clone());
            }
        }
        self.cached_logs = if self.audit_filter == "Все пользователи" {
            all
        } else {
            repo.get_audit_logs(Some(&self.audit_filter))
        };
    }
}

pub fn render_admin_panel(
    state: &mut AdminPanelState,
    repo: &Repository,
    ctx: &egui::Context,
    actor: &str,
) -> bool {
    let mut should_close = false;

    egui::Window::new("Панель управления СУБД")
        .default_width(760.0)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.tab, 0, "Пользователи и роли");
                ui.selectable_value(&mut state.tab, 1, "Журнал аудита");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Закрыть").clicked() {
                        wipe_secret(&mut state.new_pass);
                        wipe_secret(&mut state.reset_pass_val);
                        should_close = true;
                    }
                });
            });
            ui.separator();

            if !state.status_msg.is_empty() {
                ui.colored_label(egui::Color32::YELLOW, &state.status_msg);
            }

            if state.tab == 0 {
                egui::Grid::new("users_grid").striped(true).min_col_width(140.0).show(ui, |ui| {
                    ui.strong("ID");
                    ui.strong("Логин");
                    ui.strong("Роль");
                    ui.end_row();
                    for (idx, u) in state.cached_users.iter().enumerate() {
                        let sel = state.selected_user_idx == Some(idx);
                        if ui.selectable_label(sel, u.id_user.to_string()).clicked() {
                            state.selected_user_idx = Some(idx);
                        }
                        ui.label(&u.username);
                        ui.label(u.role.as_ru());
                        ui.end_row();
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Новый логин:");
                    ui.add(egui::TextEdit::singleline(&mut state.new_login).desired_width(100.0));
                    ui.label("Пароль:");
                    ui.add(egui::TextEdit::singleline(&mut state.new_pass).password(true).desired_width(100.0));
                    egui::ComboBox::from_id_salt("role_cb")
                        .selected_text(state.new_role.as_db())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut state.new_role, Role::User, "User");
                            ui.selectable_value(&mut state.new_role, Role::Admin, "Admin");
                        });
                    if ui.button("Добавить пользователя").clicked() {
                        let res = repo.add_user(actor, &state.new_login, &state.new_pass, state.new_role);
                        wipe_secret(&mut state.new_pass);
                        match res {
                            Ok(_) => {
                                state.new_login.clear();
                                state.status_msg = "Пользователь создан.".into();
                                state.refresh_users(repo);
                                state.refresh_audit(repo);
                            }
                            Err(e) => state.status_msg = e.into(),
                        }
                    }
                });

                ui.horizontal(|ui| {
                    let target = state.selected_user_idx.and_then(|i| state.cached_users.get(i)).cloned();
                    if ui.add_enabled(target.is_some(), egui::Button::new("Сменить роль")).clicked() {
                        if let Some(ref t) = target {
                            match repo.toggle_role(actor, t) {
                                Ok(_) => {
                                    state.status_msg = "Роль изменена.".into();
                                    state.refresh_users(repo);
                                    state.refresh_audit(repo);
                                }
                                Err(e) => state.status_msg = e.into(),
                            }
                        }
                    }
                    if ui.add_enabled(target.is_some(), egui::Button::new("Сбросить пароль")).clicked() {
                        state.reset_pass_target = target.clone();
                        wipe_secret(&mut state.reset_pass_val);
                    }
                    if ui.add_enabled(target.is_some(), egui::Button::new("Удалить")).clicked() {
                        if let Some(ref t) = target {
                            match repo.delete_user(actor, t) {
                                Ok(_) => {
                                    state.selected_user_idx = None;
                                    state.status_msg = "Пользователь удален.".into();
                                    state.refresh_users(repo);
                                    state.refresh_audit(repo);
                                }
                                Err(e) => state.status_msg = e.into(),
                            }
                        }
                    }
                });

                if let Some(target_user) = state.reset_pass_target.clone() {
                    ui.horizontal(|ui| {
                        ui.label(format!("Новый пароль для {}:", target_user.username));
                        ui.add(egui::TextEdit::singleline(&mut state.reset_pass_val).password(true));
                        if ui.button("Сохранить пароль").clicked() {
                            repo.reset_password(actor, &target_user, &state.reset_pass_val);
                            wipe_secret(&mut state.reset_pass_val);
                            state.reset_pass_target = None;
                            state.status_msg = "Пароль обновлен.".into();
                            state.refresh_audit(repo);
                        }
                    });
                }
            } else {
                let mut filter_changed = false;
                ui.horizontal(|ui| {
                    egui::ComboBox::from_label("Пользователь")
                        .selected_text(state.audit_filter.as_str())
                        .show_ui(ui, |ui| {
                            for u in &state.unique_logins {
                                if ui.selectable_value(&mut state.audit_filter, u.clone(), u).clicked() {
                                    filter_changed = true;
                                }
                            }
                        });
                    if ui.button("Обновить").clicked() {
                        filter_changed = true;
                    }
                    if ui.button("Очистить журнал").clicked() {
                        repo.clear_audit(actor);
                        state.audit_filter = "Все пользователи".into();
                        filter_changed = true;
                    }
                });

                if filter_changed {
                    state.refresh_audit(repo);
                }

                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    egui::Grid::new("audit_grid").striped(true).min_col_width(80.0).show(ui, |ui| {
                        ui.strong("ID");
                        ui.strong("Время");
                        ui.strong("Пользователь");
                        ui.strong("Действие");
                        ui.strong("Таблица");
                        ui.strong("Подробности");
                        ui.end_row();

                        for l in &state.cached_logs {
                            ui.label(l.id_log.to_string());
                            ui.label(&l.timestamp);
                            ui.label(&l.username);
                            ui.label(&l.action);
                            ui.label(&l.entity_name);
                            ui.label(&l.details);
                            ui.end_row();
                        }
                    });
                });
            }
        });

    should_close
}
