use eframe::{
    App, Frame,
    egui::{CentralPanel, Color32, ColorImage, Slider, TextureHandle, TextureOptions, Ui},
};
#[cfg(not(target_arch = "wasm32"))]
use eframe::{NativeOptions, run_native};
#[cfg(target_arch = "wasm32")]
use eframe::{WebOptions, WebRunner, wasm_bindgen::JsCast};
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlCanvasElement, window};

struct WallpaperApp {
    scale: f32,
    seed: f32,
    start_color: Color32,
    end_color: Color32,
    texture: Option<TextureHandle>,
}

impl Default for WallpaperApp {
    fn default() -> Self {
        Self {
            scale: 6.0,
            seed: 1.0,
            start_color: Color32::from_rgb(24, 24, 37),
            end_color: Color32::from_rgb(180, 190, 254),
            texture: Default::default(),
        }
    }
}

impl App for WallpaperApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.heading("Wallpaper Studio");

            let scale_changed = ui
                .add(Slider::new(&mut self.scale, 0.0..=100.0).text("scale"))
                .changed();

            let seed_changed = ui
                .add(Slider::new(&mut self.seed, 0.0..=100.0).text("seed"))
                .changed();

            let start_color_changed = ui.color_edit_button_srgba(&mut self.start_color).changed();
            let end_color_changed = ui.color_edit_button_srgba(&mut self.end_color).changed();

            if scale_changed
                || seed_changed
                || start_color_changed
                || end_color_changed
                || self.texture.is_none()
            {
                let image = generate_gradient(
                    480,
                    270,
                    self.scale,
                    self.seed,
                    self.start_color,
                    self.end_color,
                );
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

fn generate_gradient(
    w: usize,
    h: usize,
    scale: f32,
    seed: f32,
    start_color: Color32,
    end_color: Color32,
) -> ColorImage {
    let mut pixels = Vec::with_capacity(w * h);

    for y in 0..h {
        let v = (y as f32 / h as f32) * scale;
        for x in 0..w {
            let u = (x as f32 / w as f32) * scale;
            let t = (((u + seed).sin() + (v + seed).cos() + (u + v).sin()) / 3.0 + 1.0) * 0.5;
            pixels.push(start_color.lerp_to_gamma(end_color, t));
        }
    }
    ColorImage::new([w, h], pixels)
}
