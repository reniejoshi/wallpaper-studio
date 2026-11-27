use eframe::{
    App, Frame,
    egui::{CentralPanel, TextureHandle, Ui},
};
#[cfg(not(target_arch = "wasm32"))]
use eframe::{NativeOptions, run_native};
#[cfg(target_arch = "wasm32")]
use eframe::{WebOptions, WebRunner, wasm_bindgen::JsCast};
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlCanvasElement, window};

#[derive(Default)]
struct WallpaperApp {
    texture: Option<TextureHandle>,
}

impl App for WallpaperApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.heading("Wallpaper Studio");
            ui.label("Hello, world!");
        });
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    spawn_local(async {
        let canvas = window()
            .unwrap()
            .document()
            .unwrap()
            .get_element_by_id("canvas")
            .unwrap()
            .dyn_into::<HtmlCanvasElement>()
            .unwrap();

        WebRunner::new()
            .start(
                canvas,
                WebOptions::default(),
                Box::new(|_cc| Ok(Box::new(WallpaperApp::default()))),
            )
            .await
            .expect("eframe failed to start :(");
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let _ = run_native(
        "Wallpaper Studio",
        NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(WallpaperApp::default()))),
    );
}
