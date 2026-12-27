#![windows_subsystem = "windows"]
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

const W: f32 = 440.0;
const H: f32 = 100.0;

// (الاسم، الحرف على الأيقونة، اللي بيتفتح، اللون). غيّر القائمة دي براحتك.
const APPS: [(&str, &str, &str, [u8; 3]); 5] = [
    ("Files", "F", "shell:MyComputerFolder", [47, 140, 255]),
    ("Web", "W", "https://www.google.com", [32, 190, 160]),
    ("Notepad", "N", "notepad.exe", [245, 176, 40]),
    ("Calculator", "C", "calc.exe", [235, 90, 110]),
    ("Settings", "S", "ms-settings:", [120, 125, 145]),
];

struct Dock {
    placed: bool,
}

impl eframe::App for Dock {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // حط الدوك في نص الشاشة من تحت، فوق شريط المهام
        if !self.placed {
            if let Some(m) = ctx.input(|i| i.viewport().monitor_size) {
                let p = pos2((m.x - W) / 2.0, m.y - H - 60.0);
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(p));
                self.placed = true;
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let (mouse, quit) = ui.input(|i| {
                    (i.pointer.hover_pos(), i.pointer.secondary_clicked())
                });
                if quit {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                let p = ui.painter().clone();
                // لمعة الزجاج
                p.rect_stroke(full.shrink(1.0), 8.0, Stroke::new(1.0, Color32::from_white_alpha(90)));

                let step = W / APPS.len() as f32;
                for (n, (name, letter, target, c)) in APPS.iter().enumerate() {
                    let cx = full.left() + step * (n as f32 + 0.5);
                    // التكبير لما الماوس يقرب
                    let near = mouse.map_or(0.0, |m| (1.0 - (m.x - cx).abs() / 120.0).max(0.0));
                    let goal = 48.0 + 22.0 * near;
                    let size = ctx.animate_value_with_time(egui::Id::new(n), goal, 0.08);
                    let rect = Rect::from_min_size(
                        pos2(cx - size / 2.0, full.bottom() - 12.0 - size),
                        vec2(size, size),
                    );
                    let r = ui.interact(rect, egui::Id::new(("app", n)), Sense::click());
                    p.rect_filled(rect, size * 0.26, Color32::from_rgb(c[0], c[1], c[2]));
                    let top = Rect::from_min_size(rect.min, vec2(size, size * 0.45)).shrink(3.0);
                    p.rect_filled(top, size * 0.2, Color32::from_white_alpha(45));
                    p.text(rect.center(), Align2::CENTER_CENTER, letter, FontId::proportional(size * 0.5), Color32::WHITE);
                    if r.hovered() {
                        p.text(pos2(cx, full.top() + 10.0), Align2::CENTER_CENTER, name, FontId::proportional(13.0), Color32::WHITE);
                    }
                    if r.clicked() {
                        let _ = std::process::Command::new("explorer").arg(target).spawn();
                    }
                }
            });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([W, H])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_always_on_top()
            .with_taskbar(false),
        ..Default::default()
    };
    eframe::run_native(
        "Glass Dock",
        options,
        Box::new(|cc| {
            // بلور أكريليك من ويندوز نفسه
            let _ = window_vibrancy::apply_acrylic(cc, Some((30, 35, 55, 90)));
            // حواف مدورة (ويندوز 11)
            if let Ok(h) = cc.window_handle() {
                if let RawWindowHandle::Win32(w) = h.as_raw() {
                    let round: u32 = 2;
                    unsafe {
                        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                            w.hwnd.get() as _,
                            33,
                            &round as *const u32 as _,
                            4,
                        );
                    }
                }
            }
            Ok(Box::new(Dock { placed: false }))
        }),
    )
}
