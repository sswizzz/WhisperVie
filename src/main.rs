#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod core;
mod ui;

use crate::core::config::AppConfig;
use crate::ui::app::WhisperVieApp;
use crate::ui::fonts::setup_vietnamese_fonts;
use crate::ui::theme::apply_modern_theme;
use eframe::egui;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Không thể khởi tạo Tokio runtime"),
    );

    let config = AppConfig::load();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 740.0])
            .with_min_inner_size([880.0, 580.0])
            .with_drag_and_drop(true),
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(
        "WhisperVie",
        native_options,
        Box::new(move |cc| {
            setup_vietnamese_fonts(&cc.egui_ctx);
            apply_modern_theme(&cc.egui_ctx, config.theme);
            Ok(Box::new(WhisperVieApp::new(rt.clone(), config)))
        }),
    )
}
