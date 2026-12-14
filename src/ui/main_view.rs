use super::app::PollutionApp;
use super::dialogs::ActiveDialog;
use super::theme::{card_frame, primary_button, ACCENT_BLUE, ACCENT_PRIMARY, TEXT_MUTED};
use crate::domain::models::Role;
use crate::domain::security::wipe_secret;
use chrono::Local;
use eframe::egui;

pub fn render_main(app: &mut PollutionApp, ctx: &egui::Context) {
    let Some(user) = app.current_user.as_ref() else {
        return;
    };
    let is_admin = user.role == Role::Admin;
    let username = user.username.clone();
    let role_ru = user.role.as_ru();

    egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("Источник", |ui| {
                if ui
                    .add_enabled(is_admin, egui::Button::new("Добавить источник"))
                    .clicked()
                {
                    app.dialog = ActiveDialog::SourceForm {
                        edit_id: None,
                        name: String::new(),
                        address: String::new(),
                    };
                    ui.close_menu();
                }

                let selected_source = app
                    .sources
                    .iter()
                    .find(|s| Some(s.id_source) == app.selected_source_id);

                if ui
                    .add_enabled(
                        is_admin && selected_source.is_some(),
                        egui::Button::new("Редактировать источник"),
                    )
                    .clicked()
                {
                    if let Some(s) = selected_source {
                        app.dialog = ActiveDialog::SourceForm {
                            edit_id: Some(s.id_source),
                            name: s.name.clone(),
                            address: s.address.clone(),
                        };
                    }
                    ui.close_menu();
                }

                if ui
                    .add_enabled(
                        is_admin && selected_source.is_some(),
                        egui::Button::new("Удалить источник"),
                    )
                    .clicked()
                {
                    if let Some(s) = selected_source {
                        app.dialog = ActiveDialog::ConfirmDeleteSource {
                            id: s.id_source,
                            name: s.name.clone(),
                        };
                    }
                    ui.close_menu();
                }
            });

            ui.menu_button("Выбросы", |ui| {
                if ui
                    .add_enabled(
                        !app.sources.is_empty(),
                        egui::Button::new("Добавить выброс"),
                    )
                    .clicked()
                {
                    let def_sid = app
                        .selected_source_id
                        .unwrap_or_else(|| app.sources[0].id_source);
                    app.dialog = ActiveDialog::EmissionForm {
                        edit_id: None,
                        source_id: def_sid,
                        text: String::new(),
                        count: 10.0,
                        date: Local::now().format("%d.%m.%Y").to_string(),
                    };
                    ui.close_menu();
                }

                let selected_em = app
                    .emissions
                    .iter()
                    .find(|e| Some(e.id_emission) == app.selected_emission_id);

                if ui
                    .add_enabled(
                        selected_em.is_some(),
                        egui::Button::new("Редактировать выброс"),
                    )
                    .clicked()
                {
                    if let Some(em) = selected_em {
                        app.dialog = ActiveDialog::EmissionForm {
                            edit_id: Some(em.id_emission),
                            source_id: em.id_source,
                            text: em.text.clone(),
                            count: em.count,
                            date: em.date.clone(),
                        };
                    }
                    ui.close_menu();
                }

                if ui
                    .add_enabled(
                        is_admin && selected_em.is_some(),
                        egui::Button::new("Удалить выброс"),
                    )
                    .clicked()
                {
                    if let Some(em) = selected_em {
                        app.dialog = ActiveDialog::ConfirmDeleteEmission {
                            id: em.id_emission,
                            text: em.text.clone(),
                            count: em.count,
                        };
                    }
                    ui.close_menu();
                }

                ui.separator();
                if ui.button("Показать все выбросы").clicked() {
                    app.selected_source_id = None;
                    app.emissions = app.repo.get_emissions(None);
                    ui.close_menu();
                }
            });

            ui.menu_button("Расчет", |ui| {
                let selected_source = app
                    .sources
                    .iter()
                    .find(|s| Some(s.id_source) == app.selected_source_id);

                if ui
                    .add_enabled(
                        selected_source.is_some(),
                        egui::Button::new("Суммарные выбросы по источнику"),
                    )
                    .clicked()
                {
                    if let Some(s) = selected_source {
                        let total = app.repo.get_sum_by_source(s.id_source);
                        app.dialog = ActiveDialog::SumMessage {
                            source_name: s.name.clone(),
                            total,
                        };
                    }
                    ui.close_menu();
                }
            });

            if is_admin {
                ui.menu_button("Администрирование", |ui| {
                    if ui.button("Панель управления СУБД").clicked() {
                        app.open_admin_panel();
                        ui.close_menu();
                    }
                });
            }

            ui.menu_button("Аккаунт", |ui| {
                if ui.button("Сменить пользователя").clicked() {
                    app.current_user = None;
                    app.login_state.username.clear();
                    wipe_secret(&mut app.login_state.password);
                    app.login_state.first_focus = true;
                    app.dialog = ActiveDialog::None;
                    ui.close_menu();
                }
                if ui.button("Выход").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    });

    egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Пользователь:")
                    .color(TEXT_MUTED)
                    .size(13.0),
            );
            ui.label(egui::RichText::new(&username).strong().size(13.0));
            ui.separator();
            ui.label(egui::RichText::new("Роль:").color(TEXT_MUTED).size(13.0));
            let badge_color = if is_admin {
                ACCENT_PRIMARY
            } else {
                ACCENT_BLUE
            };
            ui.label(
                egui::RichText::new(role_ru)
                    .strong()
                    .color(badge_color)
                    .size(13.0),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new("БД: MyDataBase.db (SQLite)")
                        .color(TEXT_MUTED)
                        .size(12.0),
                );
            });
        });
    });

    // 3. Основной контент
    let mut next_selected_source: Option<i32> = None;
    let mut pending_dialog: Option<ActiveDialog> = None;

    egui::CentralPanel::default().show(ctx, |ui| {
        // --- Секция 1: Источники выбросов (Master) ---
        ui.horizontal(|ui| {
            ui.heading("Источники выбросов");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if is_admin && ui.button("+ Добавить источник").clicked() {
                    pending_dialog = Some(ActiveDialog::SourceForm {
                        edit_id: None,
                        name: String::new(),
                        address: String::new(),
                    });
                }
                let selected_source = app
                    .sources
                    .iter()
                    .find(|s| Some(s.id_source) == app.selected_source_id);
                if ui
                    .add_enabled(
                        selected_source.is_some(),
                        egui::Button::new("Σ Сумма выбросов"),
                    )
                    .on_hover_text("Рассчитать суммарный объем выбросов выбранного предприятия")
                    .clicked()
                {
                    if let Some(s) = selected_source {
                        let total = app.repo.get_sum_by_source(s.id_source);
                        pending_dialog = Some(ActiveDialog::SumMessage {
                            source_name: s.name.clone(),
                            total,
                        });
                    }
                }
            });
        });

        card_frame().show(ui, |ui| {
            let avail_w = (ui.available_width() - 24.0).max(400.0);
            egui::ScrollArea::vertical()
                .id_salt("sources_scroll")
                .max_height(155.0)
                .show(ui, |ui| {
                    egui::Grid::new("sources_table")
                        .striped(true)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.allocate_ui(egui::vec2(55.0, 20.0), |ui| {
                                ui.strong("ID");
                            });
                            ui.allocate_ui(egui::vec2(avail_w * 0.38, 20.0), |ui| {
                                ui.strong("Наименование предприятия");
                            });
                            ui.allocate_ui(egui::vec2(avail_w * 0.48, 20.0), |ui| {
                                ui.strong("Адрес");
                            });
                            ui.end_row();

                            for src in &app.sources {
                                let selected = app.selected_source_id == Some(src.id_source);
                                let r1 =
                                    ui.selectable_label(selected, format!("#{}", src.id_source));
                                let r2 = ui.selectable_label(selected, &src.name);
                                let r3 = ui.selectable_label(selected, &src.address);
                                ui.end_row();
                                if r1.clicked() || r2.clicked() || r3.clicked() {
                                    next_selected_source = Some(src.id_source);
                                }
                                if (r1.double_clicked()
                                    || r2.double_clicked()
                                    || r3.double_clicked())
                                    && is_admin
                                {
                                    pending_dialog = Some(ActiveDialog::SourceForm {
                                        edit_id: Some(src.id_source),
                                        name: src.name.clone(),
                                        address: src.address.clone(),
                                    });
                                }
                            }
                        });
                });
        });
        ui.add_space(12.0);
        // --- Секция 2: Журнал выбросов (Detail) ---
        let active_filter_label = app
            .sources
            .iter()
            .find(|s| Some(s.id_source) == app.selected_source_id)
            .map(|s| format!("— {}", s.name))
            .unwrap_or_else(|| "— Все предприятия".to_string());
        ui.horizontal(|ui| {
            ui.heading("Журнал выбросов");
            ui.label(
                egui::RichText::new(active_filter_label)
                    .color(ACCENT_BLUE)
                    .size(15.0),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(
                        !app.sources.is_empty(),
                        primary_button("+ Зарегистрировать выброс"),
                    )
                    .clicked()
                {
                    let def_sid = app
                        .selected_source_id
                        .unwrap_or_else(|| app.sources[0].id_source);
                    pending_dialog = Some(ActiveDialog::EmissionForm {
                        edit_id: None,
                        source_id: def_sid,
                        text: String::new(),
                        count: 10.0,
                        date: Local::now().format("%d.%m.%Y").to_string(),
                    });
                }
                if ui
                    .button("Показать все")
                    .on_hover_text("Сбросить фильтр по предприятию и показать все записи")
                    .clicked()
                {
                    app.selected_source_id = None;
                    app.emissions = app.repo.get_emissions(None);
                }
            });
        });
        card_frame().show(ui, |ui| {
            let avail_w = (ui.available_width() - 60.0).max(520.0);
            if app.emissions.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(28.0);
                    ui.label(
                        egui::RichText::new("Записи о выбросах для текущего фильтра отсутствуют")
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(28.0);
                });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("emissions_scroll")
                    .max_height(215.0)
                    .show(ui, |ui| {
                        egui::Grid::new("emissions_table")
                            .striped(true)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                ui.allocate_ui(egui::vec2(45.0, 20.0), |ui| {
                                    ui.strong("ID");
                                });
                                ui.allocate_ui(egui::vec2(65.0, 20.0), |ui| {
                                    ui.strong("Код ист.");
                                });
                                ui.allocate_ui(egui::vec2(avail_w * 0.25, 20.0), |ui| {
                                    ui.strong("Предприятие");
                                });
                                ui.allocate_ui(egui::vec2(85.0, 20.0), |ui| {
                                    ui.strong("Масса (т)");
                                });
                                ui.allocate_ui(egui::vec2(avail_w * 0.25, 20.0), |ui| {
                                    ui.strong("Вещество");
                                });
                                ui.allocate_ui(egui::vec2(90.0, 20.0), |ui| {
                                    ui.strong("Дата");
                                });
                                ui.end_row();
                                for em in &app.emissions {
                                    let selected = app.selected_emission_id == Some(em.id_emission);
                                    let r1 = ui
                                        .selectable_label(selected, format!("#{}", em.id_emission));
                                    let r2 =
                                        ui.selectable_label(selected, em.id_source.to_string());
                                    let r3 = ui.selectable_label(selected, &em.source_name);
                                    let r4 =
                                        ui.selectable_label(selected, format!("{:.2}", em.count));
                                    let r5 = ui.selectable_label(selected, &em.text);
                                    let r6 = ui.selectable_label(selected, &em.date);
                                    ui.end_row();
                                    if r1.clicked()
                                        || r2.clicked()
                                        || r3.clicked()
                                        || r4.clicked()
                                        || r5.clicked()
                                        || r6.clicked()
                                    {
                                        app.selected_emission_id = Some(em.id_emission);
                                    }
                                    if r1.double_clicked()
                                        || r2.double_clicked()
                                        || r3.double_clicked()
                                        || r4.double_clicked()
                                        || r5.double_clicked()
                                        || r6.double_clicked()
                                    {
                                        pending_dialog = Some(ActiveDialog::EmissionForm {
                                            edit_id: Some(em.id_emission),
                                            source_id: em.id_source,
                                            text: em.text.clone(),
                                            count: em.count,
                                            date: em.date.clone(),
                                        });
                                    }
                                }
                            });
                    });
            }
        });
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Быстрая аналитика:").color(TEXT_MUTED));
            if ui
                .add_sized([200.0, 32.0], egui::Button::new("Минимальные выбросы"))
                .clicked()
            {
                app.selected_source_id = None;
                app.emissions = app.repo.get_extreme_emissions(false);
            }
            if ui
                .add_sized([200.0, 32.0], egui::Button::new("Максимальные выбросы"))
                .clicked()
            {
                app.selected_source_id = None;
                app.emissions = app.repo.get_extreme_emissions(true);
            }
        });
    });
    if let Some(sid) = next_selected_source {
        app.selected_source_id = Some(sid);
        app.selected_emission_id = None;
        app.emissions = app.repo.get_emissions(Some(sid));
    }
    if let Some(dlg) = pending_dialog {
        app.dialog = dlg;
    }
    super::dialogs::render_dialogs(app, ctx, &username);
}
