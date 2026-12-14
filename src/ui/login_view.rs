use super::app::PollutionApp;
use super::theme::{card_frame, primary_button, ACCENT_PRIMARY, DANGER_RED, TEXT_MUTED};
use crate::domain::security::wipe_secret;
use eframe::egui;

pub struct LoginState {
    pub username: String,
    pub password: String,
    pub error: String,
    pub first_focus: bool,
}

impl Default for LoginState {
    fn default() -> Self {
        Self {
            username: String::new(),
            password: String::new(),
            error: String::new(),
            first_focus: true,
        }
    }
}

pub fn render_login(app: &mut PollutionApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(70.0);

            ui.label(
                egui::RichText::new("ЭКО-МОНИТОРИНГ")
                    .size(12.0)
                    .strong()
                    .color(ACCENT_PRIMARY),
            );
            ui.heading("Вход в информационную систему");
            ui.add_space(18.0);

            card_frame().inner_margin(24.0).show(ui, |ui| {
                ui.set_width(340.0);

                ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    ui.label(egui::RichText::new("Логин учетной записи").color(TEXT_MUTED).size(13.0));
                    let login_resp = ui.add_sized(
                        [340.0, 32.0],
                        egui::TextEdit::singleline(&mut app.login_state.username)
                            .hint_text("Введите логин..."),
                    );
                    if app.login_state.first_focus {
                        login_resp.request_focus();
                        app.login_state.first_focus = false;
                    }

                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Пароль").color(TEXT_MUTED).size(13.0));
                    ui.add_sized(
                        [340.0, 32.0],
                        egui::TextEdit::singleline(&mut app.login_state.password)
                            .password(true)
                            .hint_text("Введите пароль..."),
                    );

                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("Демо-доступ: admin / admin или user / user")
                            .size(12.0)
                            .color(TEXT_MUTED),
                    );

                    if !app.login_state.error.is_empty() {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(&app.login_state.error)
                                .color(DANGER_RED)
                                .size(13.0),
                        );
                    }

                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let can_submit = !app.login_state.username.trim().is_empty()
                            && !app.login_state.password.is_empty();

                        if ui
                            .add_enabled(can_submit, primary_button("   Войти в систему   "))
                            .clicked()
                            || (enter_pressed && can_submit)
                        {
                            let auth_result = app
                                .repo
                                .authenticate(&app.login_state.username, &app.login_state.password);
                            wipe_secret(&mut app.login_state.password);

                            if let Some(user) = auth_result {
                                app.repo.write_audit(
                                    &user.username,
                                    "Вход в систему",
                                    "Users",
                                    &format!("Выполнен вход с ролью {}", user.role.as_db()),
                                );
                                app.current_user = Some(user);
                                app.login_state.error.clear();
                                app.reload_all();
                            } else {
                                app.login_state.error = "Неверный логин или пароль.".into();
                            }
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Выход").clicked() {
                                wipe_secret(&mut app.login_state.password);
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        });
                    });
                });
            });
        });
    });
}
