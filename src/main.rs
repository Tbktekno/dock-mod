mod mint;
use eframe::egui::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
type Library = BTreeMap<String, Theme>;
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Theme {
    glass: bool,
    blur: u8,
    shine: u8,
    #[serde(default)]
    icons: bool,
    app_px: u8,
    system: bool,
    sys_px: u8,
    bg: [u8; 3],
    fg: [u8; 3],
    accent: [u8; 3],
    opacity: u8,
    radius: u8,
    border: u8,
    layout: bool,
    zone: String,
    menu: bool,
    tray: bool,
    paint: bool,
    behavior: bool,
    height: u8,
    hide: String,
    show_ms: u16,
    hide_ms: u16,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            glass: false,
            blur: 8,
            shine: 30,
            icons: true,
            app_px: 40,
            system: false,
            sys_px: 28,
            bg: [15, 25, 39],
            fg: [240, 250, 255],
            accent: [88, 224, 181],
            opacity: 72,
            radius: 10,
            border: 0,
            layout: true,
            zone: "center".into(),
            menu: false,
            tray: true,
            paint: true,
            behavior: false,
            height: 44,
            hide: "false".into(),
            show_ms: 100,
            hide_ms: 300,
        }
    }
}
fn data_dir() -> Res<PathBuf> {
    let p = PathBuf::from(std::env::var("HOME")?).join(".config/laras-panel");
    fs::create_dir_all(&p)?;
    Ok(p)
}
fn save(name: &str, obj: &impl Serialize) -> Res<()> {
    let p = data_dir()?.join(name);
    let temp = p.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec_pretty(obj)?)?;
    fs::rename(temp, p)?;
    Ok(())
}
const MINT: Color32 = Color32::from_rgb(101, 230, 186);
impl Theme {
    fn highlight(&self) -> [u8; 3] {
        let amount = if self.glass {
            self.shine.min(100) as u16
        } else {
            0
        };
        self.bg.map(|c| c + ((255 - c as u16) * amount / 100) as u8)
    }
    fn min_height(&self) -> u8 {
        let app = if self.icons {
            self.app_px.clamp(16, 56)
        } else {
            0
        };
        let system = if self.system {
            self.sys_px.clamp(10, 50)
        } else {
            0
        };
        app.max(system) + 8
    }
}
fn preview(ui: &mut Ui, t: &Theme) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 144.), Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 12., Color32::from_rgb(57, 109, 138));
    let pt = |x: f32, y: f32| pos2(r.left() + r.width() * x, r.top() + y);
    p.circle_filled(pt(0.74, 43.), 24., Color32::from_rgb(255, 216, 155));
    for (x, y, c) in [
        (0.24, 24., [47, 87, 111]),
        (0.93, 48., [35, 76, 90]),
        (0.5, 61., [28, 59, 74]),
    ] {
        p.add(Shape::convex_polygon(
            vec![pt(x - 0.65, 144.), pt(x, y), pt(x + 0.68, 144.)],
            Color32::from_rgb(c[0], c[1], c[2]),
            Stroke::NONE,
        ));
    }
    let size = if t.icons { t.app_px as f32 } else { 20. };
    let step = size + 8.;
    let sys = if t.system { t.sys_px as f32 } else { 18. };
    let h = (if t.behavior { t.height } else { 42 }).max(t.min_height()) as f32;
    let bar = Rect::from_min_max(pt(0., 144. - h), r.max);
    let [a, b, c] = t.bg;
    let fg = Color32::from_rgb(t.fg[0], t.fg[1], t.fg[2]);
    let ac = Color32::from_rgb(t.accent[0], t.accent[1], t.accent[2]);
    let alpha = (t.opacity.min(100) as u16 * 255 / 100) as u8;
    let base = Color32::from_rgba_unmultiplied(a, b, c, alpha);
    let radius = t.radius as f32;
    if t.glass {
        let [red, green, blue] = t.highlight();
        let top = Color32::from_rgba_unmultiplied(red, green, blue, alpha);
        let mut mesh = Mesh::default();
        // Horizontal slices follow the rounded outline of the panel.
        let rad = radius.min(h / 2.);
        for i in 0..=h as u32 {
            let dy = i as f32;
            let d = (rad - dy.min(h - dy)).max(0.);
            let inset = rad - (rad * rad - d * d).max(0.).sqrt();
            let col = top.lerp_to_gamma(base, dy / h);
            mesh.colored_vertex(pos2(bar.left() + inset, bar.top() + dy), col);
            mesh.colored_vertex(pos2(bar.right() - inset, bar.top() + dy), col);
            if i > 0 {
                let n = 2 * i;
                mesh.add_triangle(n - 2, n - 1, n);
                mesh.add_triangle(n, n - 1, n + 1);
            }
        }
        p.add(Shape::mesh(mesh));
        p.rect_stroke(
            bar,
            radius,
            Stroke::new(t.border as f32, ac.gamma_multiply(0.5)),
        );
    } else {
        p.rect(bar, radius, base, Stroke::new(t.border as f32, ac));
    }
    let y = bar.center().y;
    p.text(
        pos2(r.right() - 68., y),
        Align2::RIGHT_CENTER,
        "◀ ▣",
        FontId::proportional(sys),
        fg,
    );
    let x = match t.zone.as_str() {
        "left" => r.left() + 48. + step * 2.,
        "right" => r.right() - 80. - 2. * sys - step * 2.,
        _ => r.center().x,
    };
    p.text(
        pos2(
            if t.menu {
                x - 2. * step - 14.
            } else {
                r.left() + 24.
            },
            y,
        ),
        Align2::CENTER_CENTER,
        "☰",
        FontId::proportional(19.),
        fg,
    );
    for (i, col) in [
        [104, 182, 255],
        [255, 193, 95],
        [114, 221, 181],
        [181, 148, 253],
    ]
    .iter()
    .enumerate()
    {
        let o = pos2(x + step * (i as f32 - 1.5), y);
        let color = Color32::from_rgb(col[0], col[1], col[2]);
        if i == 0 {
            p.circle_filled(o, size / 2., color);
            p.circle_stroke(o, size / 4., Stroke::new(2., Color32::WHITE));
        } else {
            p.rect_filled(Rect::from_center_size(o, vec2(size, size * 0.9)), 4., color);
            p.text(
                o,
                Align2::CENTER_CENTER,
                ["", "▬", ">_", "♪"][i],
                FontId::proportional(size * 0.55),
                Color32::BLACK,
            );
        }
        if i == 2 {
            p.line_segment(
                [o + vec2(-6., size / 2. + 2.), o + vec2(6., size / 2. + 2.)],
                Stroke::new(2., ac),
            );
        }
    }
    p.text(
        pos2(r.right() - 16., y),
        Align2::RIGHT_CENTER,
        "10:24",
        FontId::proportional(14.),
        fg,
    );
}
struct App {
    t: Theme,
    tab: usize,
    panels: Vec<String>,
    panel: String,
    lib: Library,
    name: String,
    msg: String,
    confirm: Option<&'static str>,
    writable: bool,
}
impl App {
    fn new() -> Self {
        let panels = mint::panels().unwrap_or_default();
        let panel = panels.first().cloned().unwrap_or_default();
        let mut msg = if panels.is_empty() {
            "Mode desain • Buka di Cinnamon dengan panel horizontal untuk menerapkan.".into()
        } else {
            "Cadangan otomatis dibuat sebelum perubahan.".into()
        };
        let mut writable = true;
        let lib = (|| -> Res<Library> {
            let p = data_dir()?.join("tema.json");
            if !p.exists() {
                return Ok(Library::new());
            }
            Ok(serde_json::from_slice(&fs::read(p)?)?)
        })()
        .unwrap_or_else(|e| {
            msg = format!("Gagal membaca tema.json • {e}");
            writable = false;
            Library::new()
        });
        Self {
            t: Theme::default(),
            tab: 0,
            panels,
            panel,
            lib,
            name: String::new(),
            msg,
            confirm: None,
            writable,
        }
    }
    fn editor(&mut self, ui: &mut Ui) {
        let t = &mut self.t;
        match self.tab {
            0 => {
                ui.checkbox(&mut t.layout, "Atur posisi applet pada panel pilihan");
                ui.add_enabled_ui(t.layout,|ui|{
 ui.horizontal(|ui|{ui.label("Ikon aplikasi     ");for (z,l) in [("left","Kiri"),("center","Tengah"),("right","Kanan")]{ui.selectable_value(&mut t.zone,z.to_string(),l);}});
 ui.checkbox(&mut t.tray,"Letakkan jam, baki sistem, jaringan dan suara di kanan");
 ui.checkbox(&mut t.menu,"Pindahkan juga menu Mint ke tengah");
 ui.weak("Applet lain tetap di zonanya. Opsi yang dimatikan mempertahankan posisi saat ini.");
 });
                ui.separator();
                ui.checkbox(&mut t.behavior, "Ubah tinggi dan perilaku panel");
                ui.add_enabled_ui(t.behavior, |ui| {
                    ui.add(
                        Slider::new(&mut t.height, 28..=64)
                            .suffix(" px")
                            .text("Tinggi panel"),
                    );
                    ui.horizontal(|ui| {
                        for (v, l) in [
                            ("false", "Selalu tampil"),
                            ("true", "Otomatis sembunyi"),
                            ("intel", "Saat tertutup jendela"),
                        ] {
                            ui.selectable_value(&mut t.hide, v.into(), l);
                        }
                    });
                    if t.hide != "false" {
                        ui.add(
                            Slider::new(&mut t.show_ms, 0..=1500)
                                .suffix(" ms")
                                .text("Jeda tampil"),
                        );
                        ui.add(
                            Slider::new(&mut t.hide_ms, 0..=1500)
                                .suffix(" ms")
                                .text("Jeda sembunyi"),
                        );
                    }
                });
            }
            1 => {
                ui.checkbox(&mut t.icons, "Ubah ukuran ikon aplikasi berwarna");
                ui.add_enabled_ui(t.icons, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Zona aplikasi");
                        for (v, l) in [("left", "Kiri"), ("center", "Tengah"), ("right", "Kanan")] {
                            ui.selectable_value(&mut t.zone, v.into(), l);
                        }
                    });
                    ui.add(
                        Slider::new(&mut t.app_px, 16..=56)
                            .suffix(" px")
                            .text("Ikon aplikasi"),
                    );
                    ui.horizontal(|ui| {
                        for v in [24, 32, 40, 48, 56] {
                            ui.selectable_value(&mut t.app_px, v, format!("{v} px"));
                        }
                    });
                });
                ui.checkbox(
                    &mut t.system,
                    "Ubah ikon simbolis di kanan (suara, jaringan, daya)",
                );
                ui.add_enabled(
                    t.system,
                    Slider::new(&mut t.sys_px, 10..=50)
                        .suffix(" px")
                        .text("Ikon sistem"),
                );
                if t.icons || t.system {
                    ui.label(format!(
                        "Panel akan dinaikkan hingga minimal {} px jika perlu.",
                        t.min_height()
                    ));
                    ui.weak("Pilih zona tempat ikon berada. Semua ikon sejenis di zona itu ikut berubah. Untuk memindahkan aplikasi, gunakan Tata letak.");
                }
            }
            2 => {
                ui.checkbox(&mut t.paint, "Terapkan gaya pada semua panel Cinnamon");
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut t.glass, false, "Datar");
                    ui.selectable_value(&mut t.glass, true, "Kaca");
                    ui.separator();
                    ui.label("Preset");
                    for (n, bg, fg, ac, op) in [
                        (
                            "Kristal",
                            [12, 32, 52],
                            [245, 254, 255],
                            [201, 244, 255],
                            48,
                        ),
                        ("Es", [184, 216, 232], [9, 24, 39], [255; 3], 74),
                        ("Aurora", [36, 26, 76], [255; 3], [184, 162, 255], 60),
                        ("Embun", [15, 25, 39], [240, 250, 255], [88, 224, 181], 72),
                        ("Awan", [245, 248, 255], [22, 32, 47], [67, 112, 216], 90),
                        ("Senja", [48, 28, 55], [255, 238, 220], [255, 149, 102], 85),
                        ("Bening", [0, 0, 0], [255; 3], [120, 211, 255], 0),
                    ] {
                        let swatch = Color32::from_rgb(bg[0], bg[1], bg[2]);
                        let ink = Color32::from_rgb(fg[0], fg[1], fg[2]);
                        if ui
                            .add(
                                Button::new(RichText::new(n).color(ink))
                                    .fill(swatch)
                                    .stroke(Stroke::new(1., Color32::from_rgb(ac[0], ac[1], ac[2])))
                                    .rounding(8.),
                            )
                            .clicked()
                        {
                            t.bg = bg;
                            t.fg = fg;
                            t.accent = ac;
                            t.opacity = op;
                            t.glass = matches!(n, "Kristal" | "Es" | "Aurora");
                            t.border = if t.glass { 1 } else { 0 };
                            t.radius = if t.glass { 16 } else { 10 };
                            t.blur = if n == "Aurora" { 12 } else { 8 };
                            t.shine = if n == "Es" { 48 } else { 30 };
                            t.paint = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    for (label, c) in [
                        ("Latar", &mut t.bg),
                        ("Teks & ikon", &mut t.fg),
                        ("Aksen", &mut t.accent),
                    ] {
                        ui.color_edit_button_srgb(c);
                        ui.label(label);
                        ui.add_space(14.);
                    }
                });
                ui.add(
                    Slider::new(&mut t.opacity, 0..=100)
                        .suffix(" %")
                        .text("Opasitas latar"),
                );
                if t.glass {
                    ui.add(
                        Slider::new(&mut t.blur, 0..=16)
                            .suffix(" px")
                            .text("Blur latar"),
                    );
                    ui.add(
                        Slider::new(&mut t.shine, 0..=100)
                            .suffix(" %")
                            .text("Kilau bagian atas"),
                    );
                    ui.weak("Pratinjau menampilkan warna dan kilau. Blur terlihat setelah diterapkan di Cinnamon yang mendukungnya.");
                }
                ui.add(
                    Slider::new(&mut t.radius, 0..=32)
                        .suffix(" px")
                        .text("Lengkung sudut"),
                );
                ui.add(
                    Slider::new(&mut t.border, 0..=5)
                        .suffix(" px")
                        .text("Tebal garis aksen"),
                );
                ui.weak("Untuk latar sepenuhnya bening, pilih preset Bening.");
            }
            3 => {
                ui.heading("Tema saya");
                ui.weak("Simpan warna, tata letak, dan perilaku panel dalam satu tema.");
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.name)
                            .hint_text("Nama tema")
                            .char_limit(60),
                    );
                    let key = self.name.trim().to_string();
                    if ui
                        .add_enabled(
                            self.writable && !key.is_empty(),
                            Button::new(if self.lib.contains_key(&key) {
                                "Perbarui tema"
                            } else {
                                "Simpan tema"
                            }),
                        )
                        .clicked()
                    {
                        let mut lib = self.lib.clone();
                        lib.insert(key, t.clone());
                        self.msg = match save("tema.json", &lib) {
                            Ok(()) => {
                                self.lib = lib;
                                "Tema tersimpan.".into()
                            }
                            Err(e) => e.to_string(),
                        };
                    }
                });
                for (n, v) in &self.lib {
                    ui.horizontal(|ui| {
                        if ui.button("Muat").clicked() {
                            *t = v.clone();
                            self.name = n.clone();
                            self.msg = "Tema dimuat ke pratinjau.".into();
                        }
                        ui.label(n);
                    });
                }
                if ui.button("Mulai dari pengaturan bawaan Laras").clicked() {
                    *t = Theme::default();
                    self.name.clear();
                }
            }
            _ => {
                ui.heading("Pemulihan panel");
                ui.label("Pemulihan mengganti susunan applet, ukuran ikon, tinggi, pengaturan sembunyi, dan tema Cinnamon di semua panel dengan isi cadangan. Perubahan manual setelah pencadangan juga akan diganti.");
                for (f, l) in [
                    ("terakhir.json", "Batalkan penerapan terakhir"),
                    ("awal.json", "Kembali ke konfigurasi awal"),
                ] {
                    let ready =
                        !self.panel.is_empty() && data_dir().is_ok_and(|p| p.join(f).exists());
                    if ui.add_enabled(ready, Button::new(l)).clicked() {
                        self.confirm = Some(f)
                    }
                }
                if let Some(f) = self.confirm {
                    ui.horizontal(|ui| {
                        ui.label(format!("Pulihkan {f}?"));
                        if ui.button("Ya, pulihkan").clicked() {
                            self.msg = result(mint::restore(f), "Cadangan dipulihkan.");
                            self.confirm = None;
                        }
                        if ui.button("Batal").clicked() {
                            self.confirm = None;
                        }
                    });
                }
                ui.weak("Lokasi cadangan dan koleksi tema  •  ~/.config/laras-panel");
            }
        }
    }
}
fn result(r: Res<()>, ok: &str) -> String {
    match r {
        Ok(()) => ok.into(),
        Err(e) => format!("Gagal • {e}"),
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx);
    }
}
impl App {
    fn draw(&mut self, ctx: &Context) {
        CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(Color32::from_rgb(18, 25, 34))
                    .inner_margin(24.),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(10., 10.);
                ui.spacing_mut().button_padding = vec2(12., 7.);
                ui.spacing_mut().slider_width = 230.;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Laras").size(28.).strong().color(MINT));
                    ui.label("Panel Cinnamon");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !self.panels.is_empty() {
                            ComboBox::from_id_salt("panel")
                                .selected_text(title(&self.panel))
                                .show_ui(ui, |ui| {
                                    for p in &self.panels {
                                        ui.selectable_value(&mut self.panel, p.clone(), title(p));
                                    }
                                });
                        } else {
                            ui.weak("Mode desain");
                        }
                    });
                });
                preview(ui, &self.t);
                ui.weak(
                    "Simulasi tampilan  •  Ikon dan posisi sebenarnya mengikuti applet Cinnamon.",
                );
                ui.horizontal(|ui| {
                    for (i, l) in [
                        "Tata letak",
                        "Ukuran ikon",
                        "Desain tema",
                        "Tema saya",
                        "Pulihkan",
                    ]
                    .iter()
                    .enumerate()
                    {
                        if ui.selectable_value(&mut self.tab, i, *l).clicked() {
                            self.confirm = None;
                        }
                    }
                });
                ui.separator();
                let area = ui.available_height() - 86.;
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), area),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ScrollArea::vertical()
                            .max_height(area)
                            .show(ui, |ui| self.editor(ui));
                    },
                );
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !self.panel.is_empty()
                                && self.tab != 4
                                && match self.tab {
                                    1 => self.t.icons || self.t.system,
                                    2 => self.t.paint,
                                    _ => {
                                        self.t.icons
                                            || self.t.system
                                            || self.t.layout
                                            || self.t.paint
                                            || self.t.behavior
                                    }
                                },
                            Button::new(
                                RichText::new(if self.tab == 1 {
                                    "Terapkan ikon saja"
                                } else if self.tab == 2 {
                                    "Terapkan tema saja"
                                } else {
                                    "Terapkan"
                                })
                                .color(Color32::BLACK)
                                .strong(),
                            )
                            .fill(MINT)
                            .min_size(vec2(124., 40.)),
                        )
                        .clicked()
                    {
                        self.msg = result(
                            {
                                let mut opts = self.t.clone();
                                if self.tab == 1 {
                                    opts.layout = false;
                                    opts.paint = false;
                                    opts.behavior = false;
                                }
                                if self.tab == 2 {
                                    opts.layout = false;
                                    opts.behavior = false;
                                    opts.icons = false;
                                    opts.system = false;
                                }
                                mint::apply(&self.panel, &opts)
                            },
                            "Pengaturan diterapkan. Cadangan tersedia di Pulihkan.",
                        );
                    }
                    ui.label(&self.msg);
                });
            });
    }
}
fn title(p: &str) -> String {
    format!(
        "Panel {}  •  {}",
        p.split(':').next().unwrap_or(""),
        if p.ends_with("top") { "Atas" } else { "Bawah" }
    )
}
fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([800., 740.])
            .with_min_inner_size([652., 560.]),
        ..Default::default()
    };
    eframe::run_native(
        "Laras • Panel Cinnamon",
        opts,
        Box::new(|cc| {
            let mut style = Style::default();
            style.visuals = Visuals::dark();
            style.visuals.selection.bg_fill = Color32::from_rgb(24, 108, 94);
            style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(42, 55, 70);
            for v in style.text_styles.values_mut() {
                v.size += 2.;
            }
            cc.egui_ctx.set_style(style);
            Ok(Box::new(App::new()))
        }),
    )
}
#[cfg(test)]
fn smoke_gui() {
    let mut app = App::new();
    let ctx = Context::default();
    for tab in 0..5 {
        app.tab = tab;
        app.t.glass = tab == 2;
        for size in [vec2(800., 740.), vec2(652., 560.)] {
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |c| app.draw(c),
            );
            assert!(!ctx
                .tessellate(output.shapes, output.pixels_per_point)
                .is_empty());
        }
    }
}
#[test]
fn legacy_theme_keeps_existing_icons() {
    let mut saved = serde_json::to_value(Theme::default()).unwrap();
    for key in ["icons", "system", "app_px", "sys_px"] {
        saved.as_object_mut().unwrap().remove(key);
    }
    let t: Theme = serde_json::from_value(saved).unwrap();
    assert!(!t.icons && !t.system);
    assert_eq!(t.app_px, 40);
}
