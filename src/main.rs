#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod game;
mod questions;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let icon = build_window_icon();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Кто хочет стать миллионером: Базовое программирование")
            .with_inner_size([1120.0, 720.0])
            .with_min_inner_size([920.0, 620.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Кто хочет стать миллионером: Базовое программирование",
        options,
        Box::new(|cc| Ok(Box::new(ui::MillionaireApp::new(cc)))),
    )
}

/// Generates a crisp 64x64 midnight-blue & gold diamond emblem for the window/taskbar icon.
fn build_window_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let center = (size as f32 - 1.0) / 2.0;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let diamond = dx.abs() + dy.abs();

            let (r, g, b, a) = if dist > 30.5 {
                (0, 0, 0, 0)
            } else if dist > 26.5 {
                // Outer gold ring
                (245, 197, 66, 255)
            } else if (diamond - 16.0).abs() < 2.2 {
                // Inner gold diamond
                (245, 197, 66, 255)
            } else if diamond < 16.0 {
                // Deep royal blue core
                (22, 46, 118, 255)
            } else {
                // Midnight blue background
                (10, 20, 52, 255)
            };

            let idx = (y * size + x) * 4;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = a;
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}
