#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
mod domain;
mod ui;

use eframe::egui;
use ui::app::PollutionApp;

fn configure_cyrillic_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    ];

    for path in candidates {
        if let Ok(font_data) = std::fs::read(path) {
            fonts.font_data.insert(
                "sys_cyrillic".to_owned(),
                egui::FontData::from_owned(font_data),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "sys_cyrillic".to_owned());
            ctx.set_fonts(fonts);
            break;
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 660.0])
            .with_min_inner_size([740.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Программа мониторинга загрязнения окружающей среды",
        options,
        Box::new(|cc| {
            configure_cyrillic_fonts(&cc.egui_ctx);
            ui::theme::apply_custom_theme(&cc.egui_ctx);
            Ok(Box::new(PollutionApp::new()))
        }),
    )
}
