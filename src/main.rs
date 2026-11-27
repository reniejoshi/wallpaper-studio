use eframe::{
    App, Frame,
    egui::{CentralPanel, Color32, ColorImage, TextureHandle, TextureOptions, Ui},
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

            if self.texture.is_none() {
                let image = generate_gradien(480, 270);
                self.texture = Some(ui.ctx().load_texture(
                    "wallpaper",
                    image,
                    TextureOptions::LINEAR,
                ));
            }

            if let Some(texture) = &self.texture {
                ui.image((texture.id(), ui.available_size()));
            }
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

fn generate_gradien(w: usize, h: usize) -> ColorImage {
    let mut pixels = Vec::with_capacity(w * h);

    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            pixels.push(Color32::from_rgb((u * 255.0) as u8, (v * 255.0) as u8, 200));
        }
    }
    ColorImage::new([w, h], pixels)
}
