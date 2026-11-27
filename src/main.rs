use eframe::{
    App, Frame,
    egui::{CentralPanel, Color32, ColorImage, Slider, TextureHandle, TextureOptions, Ui},
};
#[cfg(not(target_arch = "wasm32"))]
use eframe::{NativeOptions, run_native};
#[cfg(target_arch = "wasm32")]
use eframe::{WebOptions, WebRunner, wasm_bindgen::JsCast};
use image::{ImageFormat, RgbaImage};
#[cfg(target_arch = "wasm32")]
use js_sys::{Array, Uint8Array};
use noise::{NoiseFn, Perlin};
#[cfg(not(target_arch = "wasm32"))]
use std::fs::write;
use std::io::Cursor;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::spawn_local;
#[cfg(target_arch = "wasm32")]
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, HtmlCanvasElement, Url, window};

const PRESETS: &[(&str, Color32, Color32)] = &[
    (
        "Catppuccin",
        Color32::from_rgb(24, 24, 37),
        Color32::from_rgb(180, 190, 254),
    ),
    (
        "Tokyo Night",
        Color32::from_rgb(26, 27, 38),
        Color32::from_rgb(122, 162, 247),
    ),
    (
        "Nord",
        Color32::from_rgb(46, 52, 64),
        Color32::from_rgb(136, 192, 208),
    ),
    (
        "Rosé Pine",
        Color32::from_rgb(25, 23, 36),
        Color32::from_rgb(235, 188, 186),
    ),
    (
        "Gruvbox",
        Color32::from_rgb(40, 40, 40),
        Color32::from_rgb(215, 153, 33),
    ),
];

struct WallpaperApp {
    scale: f32,
    seed: f32,
    start_color: Color32,
    end_color: Color32,
    texture: Option<TextureHandle>,
    warp: f32,
    octaves: u32,
}

impl Default for WallpaperApp {
    fn default() -> Self {
        Self {
            scale: 6.0,
            seed: 1.0,
            start_color: Color32::from_rgb(24, 24, 37),
            end_color: Color32::from_rgb(180, 190, 254),
            texture: Default::default(),
            warp: 0.8,
            octaves: 4,
        }
    }
}

impl App for WallpaperApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.heading("Wallpaper Studio");

            let scale_changed = ui
                .add(Slider::new(&mut self.scale, 0.0..=30.0).text("scale"))
                .changed();

            let seed_changed = ui
                .add(Slider::new(&mut self.seed, 0.0..=100.0).text("seed"))
                .changed();

            let start_color_changed = ui.color_edit_button_srgba(&mut self.start_color).changed();
            let end_color_changed = ui.color_edit_button_srgba(&mut self.end_color).changed();

            let mut preset_changed = false;
            ui.horizontal(|ui| {
                ui.label("Presets:");
                for &(name, start_color, end_color) in PRESETS {
                    if ui.button(name).clicked() {
                        self.start_color = start_color;
                        self.end_color = end_color;
                        preset_changed = true;
                    }
                }
            });

            let warp_changed = ui
                .add(Slider::new(&mut self.warp, 0.0..=3.0).text("warp"))
                .changed();
            let octaves_changed = ui
                .add(Slider::new(&mut self.octaves, 1..=6).text("octaves"))
                .changed();

            if scale_changed
                || seed_changed
                || start_color_changed
                || end_color_changed
                || preset_changed
                || warp_changed
                || octaves_changed
                || self.texture.is_none()
            {
                let image = generate_gradient(
                    480,
                    270,
                    self.scale,
                    self.seed,
                    self.start_color,
                    self.end_color,
                    self.warp as f64,
                    self.octaves,
                );
                self.texture = Some(ui.ctx().load_texture(
                    "wallpaper",
                    image,
                    TextureOptions::LINEAR,
                ));
            }

            if ui.button("Download 1080p png").clicked() {
                let high_resolution_image = generate_gradient(
                    1920,
                    1080,
                    self.scale,
                    self.seed,
                    self.start_color,
                    self.end_color,
                    self.warp as f64,
                    self.octaves,
                );
                let png_bytes = encode_png(&high_resolution_image);
                download_png(&png_bytes, "wallpaper-1080p.png");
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
    warp: f64,
    octaves: u32,
) -> ColorImage {
    let perlin = Perlin::new(seed as u32);
    let mut pixels = Vec::with_capacity(w * h);

    for y in 0..h {
        let v = (y as f64 / h as f64) * scale as f64;
        for x in 0..w {
            let u = (x as f64 / w as f64) * scale as f64;
            let wx = fractal_brownian_motion(&perlin, u, v, octaves) * warp;
            let wy = fractal_brownian_motion(&perlin, u + 5.2, v + 1.3, octaves) * warp;
            let n = fractal_brownian_motion(&perlin, u + wx, v + wy, octaves);

            let dither = (((x.wrapping_mul(1973))
                .wrapping_add(y.wrapping_mul(9277))
                .wrapping_add((seed as usize).wrapping_mul(26699)))
                & 7) as f32
                / 255.0
                - (3.5 / 255.0);

            let t = (((n + 1.0) * 0.5) as f32 + dither).clamp(0.0, 1.0);
            pixels.push(start_color.lerp_to_gamma(end_color, t as f32));
        }
    }
    ColorImage::new([w, h], pixels)
}

fn encode_png(image: &ColorImage) -> Vec<u8> {
    let mut raw_rgba = Vec::with_capacity(image.pixels.len() * 4);
    for pixel in &image.pixels {
        raw_rgba.extend_from_slice(&pixel.to_array());
    }
    let mut cursor = Cursor::new(Vec::new());
    let rgba_image =
        RgbaImage::from_raw(image.width() as u32, image.height() as u32, raw_rgba).unwrap();
    rgba_image.write_to(&mut cursor, ImageFormat::Png).unwrap();
    cursor.into_inner()
}

#[cfg(target_arch = "wasm32")]
fn download_png(bytes: &[u8], filename: &str) {
    let array = Uint8Array::from(bytes);
    let parts = Array::of1(&array.buffer());
    let opts = BlobPropertyBag::new();
    opts.set_type("image/png");

    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &opts).unwrap();
    let url = Url::create_object_url_with_blob(&blob).unwrap();

    let doc = window().unwrap().document().unwrap();
    let a = doc
        .create_element("a")
        .unwrap()
        .dyn_into::<HtmlAnchorElement>()
        .unwrap();
    a.set_href(&url);
    a.set_download(filename);
    a.click();
    Url::revoke_object_url(&url).unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
fn download_png(bytes: &[u8], filename: &str) {
    write(filename, bytes).unwrap();
}

fn fractal_brownian_motion(perlin: &Perlin, x: f64, y: f64, octaves: u32) -> f64 {
    let mut total = 0.0;
    let mut frequency = 1.0;
    let mut amplitude = 1.0;
    let mut max_amplitude = 0.0;
    for _ in 0..octaves {
        total += perlin.get([x * frequency, y * frequency]) * amplitude;
        max_amplitude += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }

    total / max_amplitude
}
