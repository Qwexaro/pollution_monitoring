use super::admin_view::AdminPanelState;
use super::dialogs::ActiveDialog;
use super::login_view::LoginState;
use crate::data::Repository;
use crate::domain::models::{Emission, Source, User};
use eframe::egui;

pub struct PollutionApp {
    pub repo: Repository,
    pub current_user: Option<User>,
    pub login_state: LoginState,
    pub sources: Vec<Source>,
    pub emissions: Vec<Emission>,
    pub selected_source_id: Option<i32>,
    pub selected_emission_id: Option<i32>,
    pub dialog: ActiveDialog,
}

impl PollutionApp {
    pub fn new() -> Self {
        let repo = Repository::open("MyDataBase.db").expect("Ошибка инициализации SQLite");
        let sources = repo.get_sources();
        let first_id = sources.first().map(|s| s.id_source);
        let emissions = repo.get_emissions(first_id);

        Self {
            repo,
            current_user: None,
            login_state: LoginState::default(),
            sources,
            emissions,
            selected_source_id: first_id,
            selected_emission_id: None,
            dialog: ActiveDialog::None,
        }
    }

    pub fn reload_all(&mut self) {
        self.sources = self.repo.get_sources();
        if let Some(sid) = self.selected_source_id {
            if !self.sources.iter().any(|s| s.id_source == sid) {
                self.selected_source_id = self.sources.first().map(|s| s.id_source);
            }
        } else {
            self.selected_source_id = self.sources.first().map(|s| s.id_source);
        }
        self.emissions = self.repo.get_emissions(self.selected_source_id);
    }

    pub fn open_admin_panel(&mut self) {
        self.dialog = ActiveDialog::Admin(AdminPanelState::new(&self.repo));
    }
}

impl eframe::App for PollutionApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.current_user.is_none() {
            super::login_view::render_login(self, ctx);
        } else {
            super::main_view::render_main(self, ctx);
        }
    }
}
