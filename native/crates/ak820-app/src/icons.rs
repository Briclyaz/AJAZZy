use eframe::egui::{self, Color32, CornerRadius, Painter, Pos2, Rect, Stroke, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Icon {
    Lightbulb,
    Paintbrush,
    Keyboard,
    Gauge,
    Layers,
    Activity,
    Settings,
    Plug,
    Unplug,
    Radio,
    Usb,
    Battery,
    BatteryCharging,
    Moon,
    WifiOff,
    VolumeOn,
    VolumeOff,
    Cable,
    MouseClick,
    Play,
    PowerOff,
    Waves,
    Cloud,
    Spline,
    Rainbow,
    Wind,
    Zap,
    Radar,
    MoveRight,
    Sparkles,
    Flower,
    RotateCw,
    AudioWave,
    Smile,
    CloudRain,
    ScanLine,
    ChevronsUp,
    Palette,
    Snowflake,
    Droplets,
    Flame,
    Orbit,
    HeartPulse,
    Shuffle,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    CircleCheck,
    CircleAlert,
    #[allow(dead_code)]
    Info,
    Close,
    Check,
    ChevronDown,
    Download,
    Upload,
    Trash,
    Search,
    Plus,
    BadgeCheck,
    HelpCircle,
    Github,
    Minimize,
}

pub fn evision_mode_icon(mode: u8) -> Icon {
    match mode {
        0 | 1 => Icon::Waves,
        2 => Icon::Cloud,
        3 => Icon::Spline,
        4 => Icon::Rainbow,
        5 => Icon::Wind,
        6 => Icon::Lightbulb,
        7 => Icon::Zap,
        8 => Icon::Radar,
        9 => Icon::MoveRight,
        10 => Icon::Sparkles,
        11 => Icon::Flower,
        12 => Icon::RotateCw,
        13 => Icon::AudioWave,
        14 => Icon::Smile,
        15 => Icon::CloudRain,
        16 => Icon::ScanLine,
        17 => Icon::ChevronsUp,
        18 => Icon::Gauge,
        20 => Icon::Palette,
        29 | 30 => Icon::AudioWave,
        _ => Icon::Lightbulb,
    }
}

pub fn hfd_mode_icon(mode: u8) -> Icon {
    match mode {
        0 => Icon::PowerOff,
        1 => Icon::Lightbulb,
        2 => Icon::Zap,
        3 => Icon::Flame,
        4 => Icon::Sparkles,
        5 => Icon::Snowflake,
        6 => Icon::Flower,
        7 => Icon::Wind,
        8 => Icon::Rainbow,
        9 => Icon::Droplets,
        10 => Icon::Spline,
        11 => Icon::Waves,
        12 => Icon::RotateCw,
        13 => Icon::AudioWave,
        14 => Icon::Orbit,
        15 => Icon::Radar,
        16 => Icon::MoveRight,
        17 => Icon::ChevronsUp,
        18 => Icon::CloudRain,
        19 => Icon::Gauge,
        128 => Icon::Palette,
        254 => Icon::HeartPulse,
        _ => Icon::Lightbulb,
    }
}

pub fn ui_icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    draw_icon(ui.painter(), rect, icon, color);
    rect
}

pub fn draw_icon(p: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let side = rect.width().min(rect.height());
    let stroke_w = (side * 0.088).clamp(1.25_f32, 2.3_f32);
    let st = Stroke::new(stroke_w, color);

    let pt = |nx: f32, ny: f32| -> Pos2 {
        Pos2::new(
            rect.center().x + (nx - 0.5) * side,
            rect.center().y + (ny - 0.5) * side,
        )
    };
    let line = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.line_segment([pt(x0, y0), pt(x1, y1)], st);
    };
    let poly = |pts: &[(f32, f32)], closed: bool| {
        let mapped: Vec<Pos2> = pts.iter().map(|&(x, y)| pt(x, y)).collect();
        if closed {
            p.add(egui::Shape::closed_line(mapped, st));
        } else {
            p.add(egui::Shape::line(mapped, st));
        }
    };
    let arc_pts = |cx: f32, cy: f32, rx: f32, ry: f32, a0_deg: f32, a1_deg: f32, steps: usize| {
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let rad = (a0_deg + (a1_deg - a0_deg) * t).to_radians();
            pts.push(pt(cx + rx * rad.cos(), cy + ry * rad.sin()));
        }
        p.add(egui::Shape::line(pts, st));
    };

    match icon {
        Icon::Lightbulb => {
            arc_pts(0.5, 0.40, 0.25, 0.25, 130.0, 410.0, 14);
            line(0.36, 0.60, 0.38, 0.72);
            line(0.64, 0.60, 0.62, 0.72);
            line(0.38, 0.74, 0.62, 0.74);
            line(0.42, 0.85, 0.58, 0.85);
        }
        Icon::Paintbrush => {
            poly(&[(0.76, 0.14), (0.86, 0.24), (0.48, 0.62), (0.38, 0.52)], true);
            poly(&[(0.38, 0.52), (0.20, 0.68), (0.16, 0.84), (0.32, 0.80), (0.48, 0.62)], false);
        }
        Icon::Keyboard => {
            let r = Rect::from_min_max(pt(0.10, 0.22), pt(0.90, 0.78));
            p.rect_stroke(r, CornerRadius::same((side * 0.12) as u8), st, egui::StrokeKind::Inside);
            for &x in &[0.24, 0.41, 0.58, 0.75] {
                line(x, 0.40, x + 0.03, 0.40);
                line(x, 0.53, x + 0.03, 0.53);
            }
            line(0.30, 0.66, 0.70, 0.66);
        }
        Icon::Gauge => {
            arc_pts(0.5, 0.58, 0.36, 0.36, 150.0, 390.0, 16);
            line(0.50, 0.58, 0.68, 0.38);
            p.circle_filled(pt(0.50, 0.58), side * 0.06, color);
        }
        Icon::Layers => {
            poly(&[(0.50, 0.14), (0.88, 0.32), (0.50, 0.50), (0.12, 0.32)], true);
            poly(&[(0.12, 0.52), (0.50, 0.70), (0.88, 0.52)], false);
            poly(&[(0.12, 0.68), (0.50, 0.86), (0.88, 0.68)], false);
        }
        Icon::Activity => {
            poly(&[(0.10, 0.52), (0.28, 0.52), (0.40, 0.20), (0.60, 0.82), (0.72, 0.52), (0.90, 0.52)], false);
        }
        Icon::Settings => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.14, st);
            p.circle_stroke(pt(0.5, 0.5), side * 0.30, st);
            for a in (0..360).step_by(45) {
                let rad = (a as f32).to_radians();
                line(0.5 + 0.30 * rad.cos(), 0.5 + 0.30 * rad.sin(), 0.5 + 0.42 * rad.cos(), 0.5 + 0.42 * rad.sin());
            }
        }
        Icon::Plug => {
            line(0.38, 0.16, 0.38, 0.34);
            line(0.62, 0.16, 0.62, 0.34);
            poly(&[(0.28, 0.34), (0.72, 0.34), (0.72, 0.52), (0.58, 0.68), (0.42, 0.68), (0.28, 0.52)], true);
            line(0.50, 0.68, 0.50, 0.88);
        }
        Icon::Unplug => {
            // Clean horizontal disconnected plug halves with clear gap in center
            line(0.12, 0.50, 0.24, 0.50);
            poly(&[(0.24, 0.32), (0.40, 0.32), (0.40, 0.68), (0.24, 0.68)], true);
            line(0.40, 0.40, 0.48, 0.40);
            line(0.40, 0.60, 0.48, 0.60);

            poly(&[(0.60, 0.32), (0.76, 0.32), (0.76, 0.68), (0.60, 0.68)], true);
            line(0.76, 0.50, 0.88, 0.50);
        }
        Icon::Radio => {
            p.circle_filled(pt(0.5, 0.55), side * 0.06, color);
            arc_pts(0.5, 0.55, 0.20, 0.20, 210.0, 330.0, 8);
            arc_pts(0.5, 0.55, 0.20, 0.20, 30.0, 150.0, 8);
            arc_pts(0.5, 0.55, 0.34, 0.34, 210.0, 330.0, 10);
            arc_pts(0.5, 0.55, 0.34, 0.34, 30.0, 150.0, 10);
        }
        Icon::Usb => {
            line(0.50, 0.86, 0.50, 0.22);
            poly(&[(0.42, 0.24), (0.50, 0.14), (0.58, 0.24)], false);
            poly(&[(0.50, 0.62), (0.26, 0.48), (0.26, 0.34)], false);
            poly(&[(0.50, 0.56), (0.74, 0.42), (0.74, 0.32)], false);
            p.circle_filled(pt(0.26, 0.32), side * 0.06, color);
        }
        Icon::Battery => {
            let r = Rect::from_min_max(pt(0.12, 0.30), pt(0.80, 0.70));
            p.rect_stroke(r, CornerRadius::same((side * 0.10) as u8), st, egui::StrokeKind::Inside);
            line(0.88, 0.42, 0.88, 0.58);
            p.rect_filled(Rect::from_min_max(pt(0.20, 0.38), pt(0.68, 0.62)), CornerRadius::same(1), color);
        }
        Icon::BatteryCharging => {
            let r = Rect::from_min_max(pt(0.12, 0.30), pt(0.80, 0.70));
            p.rect_stroke(r, CornerRadius::same((side * 0.10) as u8), st, egui::StrokeKind::Inside);
            line(0.88, 0.42, 0.88, 0.58);
            poly(&[(0.52, 0.16), (0.36, 0.50), (0.54, 0.50), (0.40, 0.84)], false);
        }
        Icon::Moon => {
            arc_pts(0.46, 0.54, 0.32, 0.32, 85.0, 355.0, 14);
            arc_pts(0.62, 0.38, 0.24, 0.24, 105.0, 265.0, 10);
        }
        Icon::WifiOff => {
            arc_pts(0.5, 0.72, 0.40, 0.40, 225.0, 315.0, 10);
            arc_pts(0.5, 0.72, 0.24, 0.24, 225.0, 315.0, 8);
            p.circle_filled(pt(0.5, 0.74), side * 0.05, color);
            line(0.18, 0.20, 0.82, 0.84);
        }
        Icon::VolumeOn => {
            poly(&[(0.16, 0.40), (0.32, 0.40), (0.50, 0.24), (0.50, 0.76), (0.32, 0.60), (0.16, 0.60)], true);
            arc_pts(0.54, 0.50, 0.16, 0.18, -45.0, 45.0, 6);
            arc_pts(0.54, 0.50, 0.28, 0.32, -50.0, 50.0, 8);
        }
        Icon::VolumeOff => {
            poly(&[(0.16, 0.40), (0.32, 0.40), (0.50, 0.24), (0.50, 0.76), (0.32, 0.60), (0.16, 0.60)], true);
            line(0.64, 0.38, 0.84, 0.62);
            line(0.84, 0.38, 0.64, 0.62);
        }
        Icon::Cable => {
            poly(&[(0.20, 0.80), (0.36, 0.80), (0.36, 0.64), (0.20, 0.64)], true);
            poly(&[(0.64, 0.36), (0.80, 0.36), (0.80, 0.20), (0.64, 0.20)], true);
            poly(&[(0.36, 0.72), (0.58, 0.72), (0.58, 0.28), (0.64, 0.28)], false);
        }
        Icon::MouseClick => {
            poly(&[(0.24, 0.18), (0.44, 0.78), (0.54, 0.54), (0.78, 0.44)], true);
            line(0.54, 0.54, 0.80, 0.80);
        }
        Icon::Play => {
            poly(&[(0.28, 0.20), (0.82, 0.50), (0.28, 0.80)], true);
        }
        Icon::PowerOff => {
            line(0.50, 0.16, 0.50, 0.46);
            arc_pts(0.50, 0.54, 0.32, 0.32, -52.0, 232.0, 14);
        }
        Icon::Waves => {
            poly(&[(0.12, 0.35), (0.30, 0.25), (0.50, 0.38), (0.70, 0.25), (0.88, 0.35)], false);
            poly(&[(0.12, 0.55), (0.30, 0.45), (0.50, 0.58), (0.70, 0.45), (0.88, 0.55)], false);
            poly(&[(0.12, 0.75), (0.30, 0.65), (0.50, 0.78), (0.70, 0.65), (0.88, 0.75)], false);
        }
        Icon::Cloud | Icon::CloudRain => {
            arc_pts(0.38, 0.48, 0.18, 0.18, 120.0, 320.0, 10);
            arc_pts(0.58, 0.44, 0.20, 0.20, 210.0, 40.0, 10);
            line(0.28, 0.62, 0.72, 0.62);
            if matches!(icon, Icon::CloudRain) {
                line(0.34, 0.72, 0.30, 0.84);
                line(0.50, 0.72, 0.46, 0.84);
                line(0.66, 0.72, 0.62, 0.84);
            }
        }
        Icon::Spline => {
            p.circle_stroke(pt(0.22, 0.76), side * 0.08, st);
            p.circle_stroke(pt(0.78, 0.24), side * 0.08, st);
            poly(&[(0.28, 0.70), (0.42, 0.36), (0.70, 0.30)], false);
        }
        Icon::Rainbow => {
            arc_pts(0.5, 0.72, 0.36, 0.36, 180.0, 360.0, 12);
            arc_pts(0.5, 0.72, 0.24, 0.24, 180.0, 360.0, 10);
            arc_pts(0.5, 0.72, 0.12, 0.12, 180.0, 360.0, 8);
        }
        Icon::Wind => {
            poly(&[(0.14, 0.34), (0.68, 0.34), (0.76, 0.24), (0.64, 0.22)], false);
            poly(&[(0.14, 0.52), (0.84, 0.52), (0.88, 0.40)], false);
            poly(&[(0.14, 0.70), (0.60, 0.70), (0.68, 0.80)], false);
        }
        Icon::Zap => {
            poly(&[(0.56, 0.12), (0.24, 0.54), (0.50, 0.54), (0.44, 0.88), (0.76, 0.44), (0.50, 0.44)], true);
        }
        Icon::Radar => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.36, st);
            p.circle_stroke(pt(0.5, 0.5), side * 0.18, st);
            line(0.50, 0.50, 0.78, 0.26);
        }
        Icon::MoveRight | Icon::ArrowRight => {
            line(0.16, 0.50, 0.84, 0.50);
            poly(&[(0.60, 0.26), (0.84, 0.50), (0.60, 0.74)], false);
        }
        Icon::ArrowLeft => {
            line(0.84, 0.50, 0.16, 0.50);
            poly(&[(0.40, 0.26), (0.16, 0.50), (0.40, 0.74)], false);
        }
        Icon::ArrowUp => {
            line(0.50, 0.84, 0.50, 0.16);
            poly(&[(0.26, 0.40), (0.50, 0.16), (0.74, 0.40)], false);
        }
        Icon::ArrowDown => {
            line(0.50, 0.16, 0.50, 0.84);
            poly(&[(0.26, 0.60), (0.50, 0.84), (0.74, 0.60)], false);
        }
        Icon::Sparkles => {
            poly(&[(0.46, 0.14), (0.54, 0.42), (0.82, 0.50), (0.54, 0.58), (0.46, 0.86), (0.38, 0.58), (0.10, 0.50), (0.38, 0.42)], true);
            line(0.76, 0.18, 0.76, 0.30);
            line(0.70, 0.24, 0.82, 0.24);
        }
        Icon::Flower => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.12, st);
            for a in (0..360).step_by(60) {
                let r = (a as f32).to_radians();
                p.circle_stroke(pt(0.5 + 0.24 * r.cos(), 0.5 + 0.24 * r.sin()), side * 0.10, st);
            }
        }
        Icon::RotateCw => {
            arc_pts(0.5, 0.5, 0.32, 0.32, -45.0, 260.0, 14);
            poly(&[(0.70, 0.18), (0.84, 0.24), (0.78, 0.40)], false);
        }
        Icon::AudioWave => {
            line(0.16, 0.44, 0.16, 0.56);
            line(0.32, 0.28, 0.32, 0.72);
            line(0.50, 0.16, 0.50, 0.84);
            line(0.68, 0.32, 0.68, 0.68);
            line(0.84, 0.42, 0.84, 0.58);
        }
        Icon::Smile => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.36, st);
            p.circle_filled(pt(0.38, 0.42), side * 0.04, color);
            p.circle_filled(pt(0.62, 0.42), side * 0.04, color);
            arc_pts(0.5, 0.50, 0.18, 0.16, 25.0, 155.0, 8);
        }
        Icon::ScanLine => {
            line(0.12, 0.50, 0.88, 0.50);
            poly(&[(0.20, 0.32), (0.20, 0.20), (0.36, 0.20)], false);
            poly(&[(0.64, 0.20), (0.80, 0.20), (0.80, 0.32)], false);
            poly(&[(0.20, 0.68), (0.20, 0.80), (0.36, 0.80)], false);
            poly(&[(0.64, 0.80), (0.80, 0.80), (0.80, 0.68)], false);
        }
        Icon::ChevronsUp => {
            poly(&[(0.24, 0.50), (0.50, 0.24), (0.76, 0.50)], false);
            poly(&[(0.24, 0.78), (0.50, 0.52), (0.76, 0.78)], false);
        }
        Icon::Palette => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.36, st);
            p.circle_filled(pt(0.36, 0.38), side * 0.055, color);
            p.circle_filled(pt(0.56, 0.34), side * 0.055, color);
            p.circle_filled(pt(0.66, 0.52), side * 0.055, color);
            p.circle_filled(pt(0.44, 0.64), side * 0.055, color);
        }
        Icon::Snowflake => {
            line(0.50, 0.14, 0.50, 0.86);
            line(0.18, 0.32, 0.82, 0.68);
            line(0.82, 0.32, 0.18, 0.68);
        }
        Icon::Droplets => {
            poly(&[(0.50, 0.16), (0.72, 0.58), (0.64, 0.80), (0.36, 0.80), (0.28, 0.58)], true);
        }
        Icon::Flame => {
            poly(&[(0.52, 0.14), (0.74, 0.48), (0.68, 0.78), (0.50, 0.86), (0.30, 0.76), (0.26, 0.52), (0.42, 0.32)], true);
        }
        Icon::Orbit => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.16, st);
            p.circle_filled(pt(0.20, 0.26), side * 0.06, color);
            p.circle_filled(pt(0.80, 0.74), side * 0.06, color);
            arc_pts(0.5, 0.5, 0.38, 0.22, 0.0, 360.0, 18);
        }
        Icon::HeartPulse => {
            poly(&[(0.12, 0.42), (0.32, 0.22), (0.50, 0.38), (0.68, 0.22), (0.88, 0.42), (0.50, 0.84)], true);
            poly(&[(0.28, 0.52), (0.42, 0.52), (0.48, 0.36), (0.56, 0.64), (0.62, 0.52), (0.72, 0.52)], false);
        }
        Icon::Shuffle => {
            poly(&[(0.16, 0.28), (0.40, 0.28), (0.62, 0.72), (0.84, 0.72)], false);
            poly(&[(0.16, 0.72), (0.40, 0.72), (0.62, 0.28), (0.84, 0.28)], false);
            poly(&[(0.72, 0.18), (0.84, 0.28), (0.72, 0.38)], false);
            poly(&[(0.72, 0.62), (0.84, 0.72), (0.72, 0.82)], false);
        }
        Icon::CircleCheck => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.38, st);
            poly(&[(0.32, 0.52), (0.45, 0.65), (0.70, 0.36)], false);
        }
        Icon::CircleAlert => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.38, st);
            line(0.50, 0.30, 0.50, 0.56);
            p.circle_filled(pt(0.50, 0.68), side * 0.045, color);
        }
        Icon::Info => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.38, st);
            line(0.50, 0.46, 0.50, 0.70);
            p.circle_filled(pt(0.50, 0.32), side * 0.045, color);
        }
        Icon::Close => {
            line(0.24, 0.24, 0.76, 0.76);
            line(0.76, 0.24, 0.24, 0.76);
        }
        Icon::Check => {
            poly(&[(0.20, 0.54), (0.42, 0.74), (0.82, 0.28)], false);
        }
        Icon::ChevronDown => {
            poly(&[(0.22, 0.36), (0.50, 0.66), (0.78, 0.36)], false);
        }
        Icon::Download => {
            line(0.50, 0.18, 0.50, 0.68);
            poly(&[(0.30, 0.48), (0.50, 0.68), (0.70, 0.48)], false);
            poly(&[(0.18, 0.70), (0.18, 0.82), (0.82, 0.82), (0.82, 0.70)], false);
        }
        Icon::Upload => {
            line(0.50, 0.68, 0.50, 0.18);
            poly(&[(0.30, 0.38), (0.50, 0.18), (0.70, 0.38)], false);
            poly(&[(0.18, 0.70), (0.18, 0.82), (0.82, 0.82), (0.82, 0.70)], false);
        }
        Icon::Trash => {
            line(0.20, 0.26, 0.80, 0.26);
            line(0.40, 0.16, 0.60, 0.16);
            poly(&[(0.26, 0.26), (0.30, 0.84), (0.70, 0.84), (0.74, 0.26)], false);
            line(0.42, 0.42, 0.42, 0.70);
            line(0.58, 0.42, 0.58, 0.70);
        }
        Icon::Search => {
            p.circle_stroke(pt(0.42, 0.42), side * 0.24, st);
            line(0.60, 0.60, 0.84, 0.84);
        }
        Icon::Plus => {
            line(0.50, 0.22, 0.50, 0.78);
            line(0.22, 0.50, 0.78, 0.50);
        }
        Icon::BadgeCheck => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.36, st);
            poly(&[(0.32, 0.50), (0.46, 0.64), (0.70, 0.36)], false);
        }
        Icon::HelpCircle => {
            p.circle_stroke(pt(0.5, 0.5), side * 0.38, st);
            arc_pts(0.5, 0.38, 0.12, 0.12, 180.0, 420.0, 8);
            p.circle_filled(pt(0.50, 0.68), side * 0.045, color);
        }
        Icon::Github => {
            p.circle_stroke(pt(0.5, 0.52), side * 0.34, st);
            line(0.36, 0.24, 0.42, 0.34);
            line(0.64, 0.24, 0.58, 0.34);
        }
        Icon::Minimize => {
            line(0.22, 0.74, 0.78, 0.74);
        }
    }
}

/// Miniature 75% keyboard thumbnail matching the active visual model
/// (used in Sidebar device card `.device__img` and Settings `.kbcard__img`).
pub fn draw_mini_keyboard(p: &Painter, rect: Rect, is_max_he: bool) {
    let w = rect.width();
    let h = rect.height();
    let case_col = if is_max_he {
        Color32::from_rgb(0x14, 0x15, 0x19)
    } else {
        Color32::from_rgb(0x28, 0x2A, 0x2F)
    };
    p.rect_filled(rect, CornerRadius::same(4), case_col);
    p.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, Color32::from_white_alpha(28)),
        egui::StrokeKind::Inside,
    );

    // Key clusters
    let pad_x = w * 0.07;
    let pad_y = h * 0.16;
    let gx = (w - pad_x * 2.0) / 15.0;
    let gy = (h - pad_y * 2.0) / 5.0;

    for r in 0..5usize {
        for c in 0..14usize {
            if r == 4 && (4..=9).contains(&c) {
                continue;
            }
            let x = rect.left() + pad_x + c as f32 * gx;
            let y = rect.top() + pad_y + r as f32 * gy;
            let kw = if r == 4 && c == 3 { gx * 6.8 } else { gx * 0.82 };
            let kh = gy * 0.76;
            let krect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, kh));
            let col = if is_max_he {
                let t = ((c as f32 / 14.0) * 0.55 + (1.0 - r as f32 / 4.0) * 0.55).clamp(0.0, 1.0);
                if t < 0.35 {
                    Color32::from_rgb(0xF6, 0xC2, 0xB5)
                } else if t < 0.65 {
                    Color32::from_rgb(0xA4, 0x6F, 0x6B)
                } else {
                    Color32::from_rgb(0x24, 0x25, 0x2A)
                }
            } else if (r == 0 && c == 0) || (r == 2 && c == 12) || (r == 4 && c == 3) {
                Color32::from_rgb(0xE3, 0xB4, 0x19)
            } else if c == 0 || r == 0 || c == 13 {
                Color32::from_rgb(0x73, 0x76, 0x7E)
            } else {
                Color32::from_rgb(0xC2, 0xC2, 0xBC)
            };
            p.rect_filled(krect, CornerRadius::same(1), col);
        }
    }

    // Top-right mini knob
    let kx = rect.right() - w * 0.095;
    let ky = rect.top() + pad_y + gy * 0.38;
    if is_max_he {
        p.circle_filled(Pos2::new(kx, ky), gy * 0.52, Color32::from_rgb(0xCF, 0xD4, 0xDD));
        p.circle_filled(Pos2::new(kx, ky), gy * 0.36, Color32::from_rgb(0x16, 0x17, 0x1B));
    } else {
        p.circle_filled(Pos2::new(kx, ky), gy * 0.48, Color32::from_rgb(0x98, 0x9C, 0xA4));
    }
}
