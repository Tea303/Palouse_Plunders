use crate::game::map::WorldMap;
use crate::game::{Game, PLAYER_RADIUS, Projectile, Screen, enemy::EnemyKind};
use macroquad::prelude::*;

fn stage_color(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}
fn stage_rect(r: Rect, c: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, c);
}
fn stage_label(s: &str, p: Vec2, sz: u16) {
    let w = measure_text(s, None, sz, 1.0).width;
    draw_rectangle(
        p.x - w * 0.5 - 6.0,
        p.y - sz as f32,
        w + 12.0,
        sz as f32 + 7.0,
        Color::new(0.08, 0.10, 0.11, 0.83),
    );
    draw_text(s, p.x - w * 0.5, p.y, sz as f32, WHITE);
}
fn stage_line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
}
fn stage_clock(p: Vec2, r: f32) {
    draw_circle(p.x, p.y, r, stage_color(38, 37, 36));
    draw_circle(p.x, p.y, r - 3.0, stage_color(247, 239, 219));
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        let d = vec2(a.cos(), a.sin());
        stage_line(p + d * (r - 6.0), p + d * (r - 3.0), 1.7, DARKGRAY);
    }
    stage_line(p, p + vec2(0.0, -r * 0.65), 2.5, BLACK);
    stage_line(p, p + vec2(r * 0.48, r * 0.15), 3.0, BLACK);
}
fn stage_tree(r: Rect) {
    let p = vec2(r.x + r.w * 0.5, r.y + r.h * 0.67);
    draw_ellipse(
        p.x + 8.0,
        p.y + 12.0,
        r.w * 0.46,
        r.h * 0.22,
        0.0,
        Color::new(0.1, 0.13, 0.09, 0.25),
    );
    draw_rectangle(
        p.x - 4.0,
        p.y - 4.0,
        8.0,
        r.h * 0.31,
        stage_color(103, 70, 39),
    );
    for (dx, dy, size, c) in [
        (-0.20, -0.14, 0.30, (47, 88, 45)),
        (0.18, -0.18, 0.32, (55, 100, 47)),
        (0.0, -0.35, 0.36, (77, 121, 58)),
        (-0.12, -0.40, 0.25, (105, 144, 67)),
    ] {
        draw_circle(
            p.x + dx * r.w,
            p.y + dy * r.h,
            size * r.w,
            stage_color(c.0, c.1, c.2),
        );
    }
}
fn draw_landmark(l: &crate::game::stage::Landmark) {
    use crate::game::stage::Style::*;
    let r = l.bounds;
    let x = r.x;
    let y = r.y;
    let w = r.w;
    let h = r.h;
    let c = vec2(x + w * 0.5, y + h * 0.5);
    if l.style == Tree {
        stage_tree(r);
        return;
    }
    if l.style == Rock {
        draw_ellipse(
            c.x + 6.0,
            c.y + 5.0,
            w * 0.45,
            h * 0.4,
            0.0,
            Color::new(0.1, 0.12, 0.1, 0.28),
        );
        draw_poly(c.x, c.y, 6, w * 0.45, 22.0, GRAY);
        draw_poly(c.x - 5.0, c.y - 5.0, 5, w * 0.32, 18.0, LIGHTGRAY);
        return;
    }
    stage_rect(
        Rect::new(x + 9.0, y + 12.0, w, h),
        Color::new(0.08, 0.09, 0.1, 0.28),
    );
    if l.style == Stadium {
        stage_rect(r, stage_color(97, 101, 106));
        stage_rect(
            Rect::new(x + 12.0, y + 12.0, w - 24.0, h - 24.0),
            stage_color(181, 183, 183),
        );
        let field = Rect::new(x + w * 0.22, y + h * 0.22, w * 0.56, h * 0.56);
        stage_rect(field, stage_color(52, 118, 68));
        for i in 0..10 {
            let stripe = Rect::new(
                field.x + field.w * i as f32 / 10.0,
                field.y,
                field.w / 10.0,
                field.h,
            );
            if i % 2 == 0 {
                stage_rect(stripe, stage_color(63, 133, 74));
            }
            stage_line(
                vec2(stripe.x, stripe.y),
                vec2(stripe.x, stripe.y + stripe.h),
                2.0,
                WHITE,
            );
        }
        draw_rectangle_lines(field.x, field.y, field.w, field.h, 3.0, WHITE);
        stage_rect(
            Rect::new(field.x, field.y, field.w * 0.09, field.h),
            stage_color(151, 25, 46),
        );
        stage_rect(
            Rect::new(field.x + field.w * 0.91, field.y, field.w * 0.09, field.h),
            stage_color(151, 25, 46),
        );
        for i in 0..9 {
            let d = 16.0 + i as f32 * 11.0;
            draw_rectangle_lines(
                x + d,
                y + d,
                w - 2.0 * d,
                h - 2.0 * d,
                3.0,
                if i % 2 == 0 { DARKGRAY } else { LIGHTGRAY },
            );
        }
        for px in [x + 15.0, x + w - 15.0] {
            for py in [y + 15.0, y + h - 15.0] {
                draw_circle(px, py, 9.0, WHITE);
                draw_circle_lines(px, py, 12.0, 3.0, DARKGRAY);
            }
        }
        stage_label("GESA FIELD", c + vec2(0.0, 10.0), 27);
        stage_label(l.name, vec2(c.x, y + h - 14.0), 20);
        return;
    }
    if l.style == Silo {
        draw_rectangle(
            x + 5.0,
            y + h * 0.18,
            w - 10.0,
            h * 0.74,
            stage_color(159, 168, 170),
        );
        for i in 1..8 {
            let px = x + 5.0 + (w - 10.0) * i as f32 / 8.0;
            stage_line(vec2(px, y + h * 0.2), vec2(px, y + h * 0.90), 1.6, GRAY);
        }
        draw_ellipse(c.x, y + h * 0.19, w * 0.49, h * 0.20, 0.0, LIGHTGRAY);
        draw_ellipse(c.x, y + h * 0.91, w * 0.42, h * 0.08, 0.0, GRAY);
        stage_label(l.name, vec2(c.x, y + h + 10.0), 15);
        return;
    }
    let (wall, roof, trim) = match l.style {
        Barn => (
            stage_color(153, 49, 42),
            stage_color(99, 44, 37),
            stage_color(241, 225, 191),
        ),
        Farmhouse => (
            stage_color(218, 208, 183),
            stage_color(88, 91, 96),
            stage_color(249, 245, 232),
        ),
        ClockTower | Thompson | Academic | Flatiron => (
            stage_color(143, 74, 60),
            stage_color(94, 91, 91),
            stage_color(226, 206, 170),
        ),
        Glass | Visitor => (
            stage_color(135, 146, 145),
            stage_color(77, 99, 113),
            stage_color(222, 222, 206),
        ),
        Library => (
            stage_color(186, 177, 155),
            stage_color(114, 119, 121),
            stage_color(239, 230, 208),
        ),
        Shiki => (
            stage_color(162, 107, 80),
            stage_color(77, 75, 73),
            stage_color(244, 226, 190),
        ),
        _ => (
            stage_color(164, 94, 73),
            stage_color(92, 86, 81),
            stage_color(234, 219, 188),
        ),
    };
    stage_rect(r, wall);
    let roof_h = h * 0.55;
    stage_rect(Rect::new(x + 4.0, y + 4.0, w - 8.0, roof_h), roof);
    if matches!(l.style, Barn | Farmhouse | ClockTower | Thompson) {
        draw_triangle(
            vec2(x + 4.0, y + roof_h),
            vec2(x + w * 0.5, y + 5.0),
            vec2(x + w - 4.0, y + roof_h),
            stage_color(74, 67, 66),
        );
        draw_triangle(
            vec2(x + 4.0, y + roof_h),
            vec2(x + w * 0.5, y + 5.0),
            vec2(x + w * 0.5, y + roof_h),
            roof,
        );
        stage_line(
            vec2(x + w * 0.5, y + 6.0),
            vec2(x + w * 0.5, y + roof_h),
            3.0,
            trim,
        );
    } else {
        stage_rect(
            Rect::new(x + 10.0, y + 10.0, w - 20.0, roof_h - 14.0),
            stage_color(128, 128, 126),
        );
        for i in 0..3 {
            let px = x + w * (0.22 + i as f32 * 0.25);
            stage_rect(Rect::new(px, y + h * 0.16, w * 0.10, h * 0.13), DARKGRAY);
            draw_rectangle_lines(px, y + h * 0.16, w * 0.10, h * 0.13, 2.0, LIGHTGRAY);
        }
    }
    // Roof seams and facade courses make large structures legible at gameplay zoom.
    for row in 1..((roof_h / 12.0) as usize).min(22) {
        let yy = y + row as f32 * 12.0;
        stage_line(
            vec2(x + 7.0, yy),
            vec2(x + w - 7.0, yy),
            1.1,
            Color::new(0.08, 0.07, 0.06, 0.17),
        );
    }
    if matches!(
        l.style,
        ClockTower | Thompson | Academic | Shop | Shiki | Flatiron
    ) {
        for row in 0..((h * 0.45 / 9.0) as usize) {
            let yy = y + roof_h + row as f32 * 9.0;
            stage_line(
                vec2(x + 2.0, yy),
                vec2(x + w - 2.0, yy),
                0.8,
                Color::new(0.83, 0.67, 0.51, 0.19),
            );
            for col in 0..((w / 20.0) as usize) {
                let xx = x + 4.0 + col as f32 * 20.0 + (row % 2) as f32 * 10.0;
                if xx < x + w - 2.0 {
                    stage_line(
                        vec2(xx, yy),
                        vec2(xx, (yy + 9.0).min(y + h)),
                        0.8,
                        Color::new(0.83, 0.67, 0.51, 0.16),
                    );
                }
            }
        }
    }
    if matches!(l.style, Glass | Visitor) {
        stage_rect(
            Rect::new(x + 10.0, y + h * 0.60, w - 20.0, h * 0.35),
            stage_color(57, 85, 105),
        );
        for i in 0..((w / 22.0) as usize) {
            let xx = x + 11.0 + i as f32 * 22.0;
            stage_line(vec2(xx, y + h * 0.60), vec2(xx, y + h * 0.95), 2.0, trim);
        }
    }
    stage_line(vec2(x, y + roof_h), vec2(x + w, y + roof_h), 5.0, trim);
    if matches!(l.style, Barn) {
        let door = Rect::new(x + w * 0.30, y + h * 0.65, w * 0.40, h * 0.35);
        stage_rect(door, stage_color(85, 40, 28));
        draw_rectangle_lines(door.x, door.y, door.w, door.h, 4.0, trim);
        stage_line(
            vec2(door.x, door.y),
            vec2(door.x + door.w, door.y + door.h),
            4.0,
            trim,
        );
        stage_line(
            vec2(door.x + door.w, door.y),
            vec2(door.x, door.y + door.h),
            4.0,
            trim,
        );
    } else {
        let count = ((w / 46.0) as i32).clamp(3, 12);
        let step = w / (count + 1) as f32;
        for i in 1..=count {
            let px = x + step * i as f32;
            let wy = y + h * 0.68;
            let ww = step * 0.55;
            let wh = h * 0.18;
            stage_rect(
                Rect::new(px - ww * 0.5 - 2.0, wy - 2.0, ww + 4.0, wh + 4.0),
                trim,
            );
            stage_rect(
                Rect::new(px - ww * 0.5, wy, ww, wh),
                stage_color(39, 64, 79),
            );
            draw_triangle(
                vec2(px - ww * 0.5, wy),
                vec2(px + ww * 0.5, wy),
                vec2(px - ww * 0.5, wy + wh),
                stage_color(80, 119, 135),
            );
            stage_line(vec2(px, wy), vec2(px, wy + wh), 1.5, trim);
        }
        stage_rect(
            Rect::new(x + w * 0.43, y + h * 0.83, w * 0.14, h * 0.17),
            stage_color(37, 49, 54),
        );
    }
    if l.style == ClockTower {
        let tw = w * 0.24;
        let tx = c.x - tw * 0.5;
        let ty = y + h * 0.02;
        stage_rect(Rect::new(tx, ty, tw, h * 0.64), stage_color(151, 54, 48));
        stage_rect(Rect::new(tx - 6.0, ty, tw + 12.0, h * 0.08), trim);
        stage_rect(Rect::new(tx - 5.0, ty + h * 0.18, tw + 10.0, 5.0), trim);
        stage_clock(vec2(c.x, ty + h * 0.13), tw * 0.34);
        stage_line(vec2(c.x, ty), vec2(c.x, ty - 19.0), 3.0, trim);
    }
    if matches!(l.style, Shop | Shiki | Flatiron) {
        let awning = if l.style == Shiki {
            stage_color(157, 29, 42)
        } else {
            stage_color(49, 108, 91)
        };
        stage_rect(Rect::new(x + 8.0, y + h * 0.59, w - 16.0, h * 0.10), awning);
        for i in 0..((w / 20.0) as usize) {
            if i % 2 == 0 {
                stage_rect(
                    Rect::new(x + 8.0 + i as f32 * 20.0, y + h * 0.59, 10.0, h * 0.10),
                    trim,
                );
            }
        }
    }
    if l.style == Flatiron {
        stage_clock(vec2(c.x, y + h * 0.50), 18.0);
    }
    if l.style == Visitor {
        stage_rect(
            Rect::new(x + 10.0, y + h * 0.05, w * 0.22, h * 0.50),
            stage_color(149, 31, 49),
        );
        stage_label("WSU", vec2(c.x, y + h * 0.46), 34);
    }
    if l.style == Shiki {
        stage_label("SHIKI", vec2(c.x, y + h * 0.49), 30);
    }
    stage_line(
        vec2(x, y + h),
        vec2(x + w, y + h),
        3.0,
        stage_color(69, 66, 60),
    );
    stage_label(
        l.name,
        vec2(c.x, y + h + 12.0),
        if w > 250.0 { 18 } else { 15 },
    );
}
fn draw_stage_environment(world: &WorldMap, time: f32, view: Rect) {
    use crate::game::stage::{self, Stage};
    let s = world.stage();
    let size = world.size();
    stage_rect(
        Rect::new(0.0, 0.0, size.x, size.y),
        match s {
            Stage::Fields => stage_color(126, 145, 74),
            Stage::Campus => stage_color(91, 130, 72),
            Stage::Downtown => stage_color(119, 134, 99),
        },
    );
    if s == Stage::Fields {
        let colors = [
            stage_color(117, 142, 65),
            stage_color(199, 162, 72),
            stage_color(95, 128, 56),
            stage_color(206, 171, 80),
            stage_color(130, 150, 70),
        ];
        let edges = [0.0, 210.0, 420.0, 660.0, 910.0, 1200.0];
        for (i, c) in colors.into_iter().enumerate() {
            let mut x = 0.0;
            while x < size.x {
                let nx = (x + 40.0).min(size.x);
                let a = vec2(x, stage::field_edge(edges[i], x));
                let b = vec2(nx, stage::field_edge(edges[i], nx));
                let d = vec2(x, stage::field_edge(edges[i + 1], x));
                let e = vec2(nx, stage::field_edge(edges[i + 1], nx));
                draw_triangle(a, b, e, c);
                draw_triangle(a, e, d, c);
                x = nx;
            }
        }
        for row in 0..23 {
            let base = 420.0 + row as f32 * 40.0;
            let mut x = 0.0;
            while x < size.x {
                let nx = (x + 75.0).min(size.x);
                let a = vec2(x, stage::field_edge(base * 0.5, x));
                let b = vec2(nx, stage::field_edge(base * 0.5, nx));
                if stage::wheat(s, (a + b) * 0.5) {
                    stage_line(a, b, 2.0, Color::new(0.38, 0.27, 0.08, 0.22));
                }
                x = nx;
            }
        }
        let mut x = 0.0;
        while x < size.x {
            let nx = (x + 40.0).min(size.x);
            let a = vec2(x, stage::field_road(x));
            let b = vec2(nx, stage::field_road(nx));
            stage_line(a, b, 140.0, stage_color(109, 91, 61));
            stage_line(a, b, 118.0, stage_color(178, 150, 105));
            for offset in [-30.0, 30.0] {
                stage_line(
                    a + vec2(0.0, offset),
                    b + vec2(0.0, offset),
                    3.0,
                    stage_color(139, 115, 82),
                );
            }
            x = nx;
        }
        // Decorative livestock in an open farm paddock. These do not affect combat collision.
        let pen = Rect::new(2180.0, 1580.0, 340.0, 285.0);
        stage_rect(pen, stage_color(144, 153, 88));
        for i in 0..6 {
            let p = vec2(
                pen.x + 40.0 + (i % 3) as f32 * 100.0 + (time * 0.6 + i as f32).sin() * 15.0,
                pen.y + 60.0 + (i / 3) as f32 * 125.0,
            );
            draw_ellipse(
                p.x + 3.0,
                p.y + 10.0,
                20.0,
                7.0,
                0.0,
                Color::new(0.1, 0.1, 0.07, 0.24),
            );
            draw_ellipse(p.x, p.y, 20.0, 12.0, 0.0, WHITE);
            draw_circle(p.x - 9.0, p.y, 7.0, DARKGRAY);
            draw_circle(p.x + 15.0, p.y - 4.0, 9.0, WHITE);
            draw_circle(p.x + 19.0, p.y - 2.0, 4.0, PINK);
            for dx in [-11.0, 10.0] {
                stage_line(p + vec2(dx, 6.0), p + vec2(dx, 16.0), 4.0, DARKGRAY);
            }
        }
        for i in 0..7 {
            let p = vec2(
                2560.0 + i as f32 * 20.0,
                1050.0 + (i as f32 + time).sin() * 9.0,
            );
            draw_circle(p.x, p.y, 7.0, WHITE);
            draw_circle(p.x + 5.0, p.y - 5.0, 4.0, WHITE);
            draw_circle(p.x + 5.0, p.y - 9.0, 2.5, RED);
        }
        for side in [0, 1] {
            let y = pen.y + side as f32 * pen.h;
            for i in 0..=10 {
                let x = pen.x + i as f32 * pen.w / 10.0;
                if i == 5 {
                    continue;
                }
                stage_line(
                    vec2(x, y - 10.0),
                    vec2(x, y + 4.0),
                    4.0,
                    stage_color(106, 72, 41),
                );
            }
            for dy in [-7.0, 0.0] {
                stage_line(
                    vec2(pen.x, y + dy),
                    vec2(pen.x + pen.w * 0.43, y + dy),
                    3.0,
                    stage_color(151, 103, 58),
                );
                stage_line(
                    vec2(pen.x + pen.w * 0.57, y + dy),
                    vec2(pen.x + pen.w, y + dy),
                    3.0,
                    stage_color(151, 103, 58),
                );
            }
        }
        stage_label(
            "Farm paddock",
            vec2(pen.x + pen.w * 0.5, pen.y + pen.h + 15.0),
            19,
        );
    } else {
        for r in s.pavement() {
            stage_rect(*r, stage_color(186, 181, 165));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, stage_color(151, 150, 141));
        }
        if s == Stage::Campus {
            stage_rect(
                Rect::new(2880.0, 0.0, 210.0, 2400.0),
                stage_color(78, 82, 86),
            );
            for i in 0..30 {
                stage_line(
                    vec2(2985.0, i as f32 * 80.0 + 10.0),
                    vec2(2985.0, i as f32 * 80.0 + 45.0),
                    3.0,
                    YELLOW,
                );
            }
            stage_rect(
                Rect::new(200.0, 280.0, 1160.0, 330.0),
                stage_color(72, 119, 67),
            );
            draw_rectangle_lines(
                215.0,
                295.0,
                1130.0,
                300.0,
                3.0,
                Color::new(1.0, 1.0, 1.0, 0.32),
            );
            stage_label("Rogers Field", vec2(780.0, 450.0), 25);
            stage_label("Stadium Way", vec2(2985.0, 1200.0), 22);
            stage_label("Glenn Terrell Mall", vec2(1400.0, 1240.0), 25);
            for i in 0..12 {
                let px = 1920.0 + i as f32 * 75.0;
                stage_line(vec2(px, 2100.0), vec2(px, 2160.0), 2.0, WHITE);
            }
            stage_label("Campus parking", vec2(2440.0, 2155.0), 18);
        } else {
            for r in [
                Rect::new(0.0, 1095.0, 3200.0, 200.0),
                Rect::new(0.0, 1750.0, 3200.0, 130.0),
                Rect::new(1440.0, 0.0, 240.0, 2400.0),
                Rect::new(2530.0, 0.0, 140.0, 2400.0),
            ] {
                stage_rect(r, stage_color(77, 82, 87));
            }
            stage_rect(
                Rect::new(0.0, 405.0, 3200.0, 130.0),
                stage_color(63, 116, 145),
            );
            for i in 0..48 {
                let x = i as f32 * 70.0;
                let y = 435.0 + (i as f32 * 0.82 + time * 0.7).sin() * 22.0;
                stage_line(
                    vec2(x, y),
                    vec2(x + 35.0, y),
                    2.0,
                    Color::new(0.68, 0.85, 0.88, 0.28),
                );
            }
            for (x, w) in [(1410.0, 300.0), (2510.0, 180.0)] {
                stage_rect(Rect::new(x, 392.0, w, 155.0), stage_color(112, 114, 115));
                for side in [x + 8.0, x + w - 8.0] {
                    stage_line(
                        vec2(side, 392.0),
                        vec2(side, 547.0),
                        7.0,
                        stage_color(212, 173, 111),
                    );
                    for i in 0..6 {
                        draw_circle(side, 400.0 + i as f32 * 28.0, 5.0, DARKGRAY);
                    }
                }
            }
            for i in 0..40 {
                let x = i as f32 * 80.0 + 10.0;
                stage_line(vec2(x, 1195.0), vec2(x + 38.0, 1195.0), 3.0, WHITE);
            }
            for x in [1435.0, 1680.0, 2515.0, 2670.0] {
                for i in 0..7 {
                    stage_rect(Rect::new(x, 1100.0 + i as f32 * 26.0, 13.0, 15.0), WHITE);
                }
            }
            stage_label("E Main Street", vec2(1600.0, 1170.0), 24);
            stage_label("Paradise Street", vec2(1550.0, 1820.0), 22);
            stage_label("Spring Street bridge", vec2(2600.0, 480.0), 18);
            stage_label("South Fork Palouse River", vec2(970.0, 485.0), 20);
        }
    }
    let visible = Rect::new(
        view.x - 100.0,
        view.y - 100.0,
        view.w + 200.0,
        view.h + 200.0,
    );
    let mut landmarks: Vec<_> = s
        .landmarks()
        .iter()
        .filter(|l| stage::intersects(l.bounds, visible))
        .collect();
    landmarks.sort_by(|a, b| (a.bounds.y + a.bounds.h).total_cmp(&(b.bounds.y + b.bounds.h)));
    for l in landmarks {
        draw_landmark(l);
    }
}

pub fn draw(game: &Game, world: &WorldMap) {
    clear_background(Color::from_rgba(28, 39, 34, 255));

    let center_y = screen_height() * 0.5;
    match game.screen() {
        Screen::Menu => {
            draw_palouse_menu(world);
        }
        Screen::Playing => {
            let view_size = (vec2(screen_width(), screen_height()) * game.camera_zoom_scale())
                .min(world.size());
            let view = world.follow_rect(game.player_position(), view_size);
            let mut camera = Camera2D::from_display_rect(view);
            camera.zoom.y = camera.zoom.y.abs();
            camera.target += game.shake_offset();
            set_camera(&camera);
            draw_stage_environment(world, game.elapsed(), view);
            draw_reactive_grass(game, world, view);
            draw_weapon_ground(game);
            for gem in game.experience_gems() {
                draw_glowing_gem(gem, game.elapsed());
            }
            for enemy in game.enemies() {
                draw_attack_warning(enemy.as_ref(), game.elapsed());
            }
            let mut visible_enemies: Vec<_> = game.enemies().iter().collect();
            visible_enemies.sort_by(|a, b| a.position().y.total_cmp(&b.position().y));
            for enemy in visible_enemies {
                draw_campus_enemy(
                    enemy.kind(),
                    enemy.position(),
                    enemy.kind().radius() * 1.25,
                    enemy.visual(),
                );
                draw_enemy_throw_motion(enemy.as_ref());
                draw_campus_police_weapon(enemy.as_ref(), game.player_position());
            }
            for shot in game.hostile_shots() {
                draw_motion_hostile_projectile(shot, game.elapsed());
            }
            for shot in game.projectiles() {
                let direction = (shot.position - game.player_position()).normalize_or_zero();
                fx_line(
                    shot.position - direction * 16.0,
                    shot.position,
                    2.1,
                    Color::new(1.0, 0.84, 0.43, 0.42),
                );
                draw_circle(
                    shot.position.x,
                    shot.position.y,
                    Projectile::RADIUS,
                    stage_color(210, 185, 119),
                );
                draw_circle(shot.position.x - 1.0, shot.position.y - 1.0, 1.5, WHITE);
            }
            for (from, to, t) in game.arsenal().pitchfork_effects() {
                draw_pitchfork(from, to, t);
            }
            if let Some((center, t)) = game.arsenal().scythe_effect() {
                draw_scythe(game, center, t);
            }
            if let Some((pos, dir, trail)) = game.arsenal().boomerang_effect() {
                draw_boomerang(pos, dir, trail, game.elapsed());
            }
            let player = game.player_position();
            if let Some(shot) = game.projectiles().last() {
                let d = (shot.position - player).try_normalize().unwrap_or(Vec2::X);
                let n = fx_normal(d);
                let grip = player + d * 10.0;
                let head = grip + d * 8.0;
                fx_line(grip, head, 3.5, stage_color(113, 68, 37));
                fx_line(
                    head,
                    head + d * 5.0 + n * 5.0,
                    2.8,
                    stage_color(152, 95, 50),
                );
                fx_line(
                    head,
                    head + d * 5.0 - n * 5.0,
                    2.8,
                    stage_color(152, 95, 50),
                );
                fx_line(
                    head + d * 5.0 + n * 5.0,
                    head + d * 5.0 - n * 5.0,
                    1.2,
                    stage_color(220, 170, 85),
                );
            }
            let player_color = if game.is_dashing() {           
                WHITE                                        
            } else if game.player_touching_enemy() {
                RED
            } else {
                SKYBLUE
            };
            draw_circle_lines(player.x, player.y, PLAYER_RADIUS, 3.0, player_color);
            draw_dash_ring(player, game.dash_status(), game.is_dashing());
            for number in game.damage_numbers() {
                let opacity =
                    (number.remaining / crate::game::enemy::DamageNumber::DURATION).clamp(0.0, 1.0);
                let text = number.value.to_string();
                let size = if number.boss { 20 } else { 16 };
                let width = measure_text(&text, None, size, 1.0).width;
                let x = number.position.x - width * 0.5;
                let y = number.position.y;
                draw_text(
                    &text,
                    x + 1.0,
                    y + 1.0,
                    size as f32,
                    Color::new(0.08, 0.06, 0.04, opacity),
                );
                draw_text(
                    &text,
                    x,
                    y,
                    size as f32,
                    Color::new(1.0, if number.boss { 0.67 } else { 0.94 }, 0.42, opacity),
                );
            }
            set_default_camera();
            draw_damage_flash(game.damage_flash_alpha());
            let seconds = game.elapsed() as u32;
            let timer = format!(
                "Survived: {:02}:{:02} / {:02}:00",
                seconds / 60,
                seconds % 60,
                crate::game::enemy::RUN_SECONDS as u32 / 60
            );
            draw_text(&timer, 20.0, 32.0, 24.0, WHITE);
            let count = format!(
                "Enemies: {}   Defeated: {}",
                game.enemies().len(),
                game.defeated()
            );
            draw_text(&count, 20.0, 56.0, 20.0, WHITE);
            let hp = format!("HP: {}/{}", game.player_health(), game.player_max_health());
            draw_text(&hp, 20.0, 80.0, 20.0, WHITE);
            let fraction =
                (game.player_health() as f32 / game.player_max_health() as f32).clamp(0.0, 1.0);
            let health_color = if fraction > 0.5 {
                LIME
            } else if fraction > 0.25 {
                YELLOW
            } else {
                RED
            };
            draw_rectangle(20.0, 88.0, 180.0, 12.0, DARKGRAY);
            draw_rectangle(20.0, 88.0, 180.0 * fraction, 12.0, health_color);
            draw_rectangle_lines(20.0, 88.0, 180.0, 12.0, 1.0, WHITE);
            let dropped_xp: u32 = game.experience_gems().iter().map(|gem| gem.value).sum();
            let (level, progress, required) = game.level_progress();
            let level_text = format!("Level: {}   XP: {}/{}", level, progress, required);
            draw_text(&level_text, 20.0, 124.0, 20.0, WHITE);
            let xp_fraction = progress as f32 / required as f32;
            draw_rectangle(20.0, 132.0, 180.0, 12.0, DARKGRAY);
            draw_rectangle(20.0, 132.0, 180.0 * xp_fraction, 12.0, SKYBLUE);
            draw_rectangle_lines(20.0, 132.0, 180.0, 12.0, 1.0, WHITE);
            let gems = format!(
                "Total XP: {}   On ground: {}",
                game.experience(),
                dropped_xp
            );
            draw_text(&gems, 20.0, 164.0, 20.0, WHITE);
            let weapons = format!("Weapons: {}", game.arsenal().names());
            draw_text(world.stage().name(), 20.0, 236.0, 18.0, GOLD);
            draw_text(&weapons, 20.0, 188.0, 18.0, WHITE);
            let wave = if game.elapsed() >= crate::game::enemy::RUN_SECONDS as f32 {
                "Final battle - defeat remaining bosses".to_string()
            } else {
                format!(
                    "Wave: {}/{}",
                    game.wave(),
                    crate::game::enemy::RUN_SECONDS as u32 / 60
                )
            };
            let wave = format!(
                "{} | Wave enemies left: {}",
                wave,
                game.current_wave_alive()
            );
            draw_text(&wave, 20.0, 212.0, 20.0, WHITE);
            if game.bosses_alive() > 0 {
                let bosses = format!("BOSSES ACTIVE: {}", game.bosses_alive());
                centered(&bosses, 32.0, 26, RED);
                for (i, boss) in game
                    .enemies()
                    .iter()
                    .filter(|e| e.kind().is_boss())
                    .enumerate()
                {
                    let hp = boss.health().fraction();
                    let phase = if hp <= 0.25 {
                        4
                    } else if hp <= 0.5 {
                        3
                    } else if hp <= 0.75 {
                        2
                    } else {
                        1
                    };
                    let text = format!(
                        "{}  {}%  P{}",
                        boss.kind().name(),
                        (hp * 100.0).ceil() as u32,
                        phase
                    );
                    let width = measure_text(&text, None, 17, 1.0).width;
                    draw_text(
                        &text,
                        screen_width() - width - 16.0,
                        56.0 + i as f32 * 20.0,
                        17.0,
                        GOLD,
                    );
                }
            }
            centered(
                "WASD / Arrows: Move   |   Space: Dash   |   Esc: Pause", 
                screen_height() - 18.0,
                20,
                LIGHTGRAY,
            );
        }
        Screen::Paused => {
            centered("Paused", center_y - 10.0, 40, WHITE);
            let timer = format!("Survived: {:.1}s", game.elapsed());
            centered(&timer, center_y + 24.0, 22, WHITE);
            centered(
                "Esc: Resume   |   Enter: Main Menu",
                center_y + 55.0,
                20,
                LIGHTGRAY,
            );
        }
        Screen::UpgradeSelection => {
            use crate::game::arsenal::ExtraWeapon;
            centered("LEVEL UP!", center_y - 150.0, 40, YELLOW);
            let remaining = format!("Choose an upgrade ({} remaining)", game.pending_upgrades());
            centered(&remaining, center_y - 113.0, 22, WHITE);
            let damage = game.damage_upgrades();
            let damage_max = crate::game::MAX_DAMAGE_UPGRADES;
            let damage_text = if damage == damage_max {
                "1: Attack damage (MAX)".to_string()
            } else {
                format!("1: Attack damage +1 ({}/{})", damage, damage_max)
            };
            centered(
                &damage_text,
                center_y - 72.0,
                24,
                if damage == damage_max { GRAY } else { WHITE },
            );
            let speed = game.attack_speed_upgrades();
            let speed_max = crate::game::MAX_ATTACK_SPEED_UPGRADES;
            let speed_text = if speed == speed_max {
                "2: Attack speed (MAX)".to_string()
            } else {
                format!("2: Attack interval -20% ({}/{})", speed, speed_max)
            };
            centered(
                &speed_text,
                center_y - 40.0,
                24,
                if speed == speed_max { GRAY } else { WHITE },
            );
            centered("3: Movement speed +10%", center_y - 8.0, 24, WHITE);
            for (index, weapon, name) in [
                (4, ExtraWeapon::Pitchfork, "Pitchfork"),
                (5, ExtraWeapon::Scythe, "Scythe"),
                (6, ExtraWeapon::Boomerang, "Boomerang"),
            ] {
                let owned = game.arsenal().is_unlocked(weapon);
                let option = format!(
                    "{}: {}{}",
                    index,
                    name,
                    if owned { " (owned)" } else { " (unlock)" }
                );
                centered(
                    &option,
                    center_y + 24.0 + (index - 4) as f32 * 32.0,
                    24,
                    if owned { GRAY } else { WHITE },
                );
            }
            let (_, max_dashes, _, _) = game.dash_status();        
            let dash_maxed = max_dashes >= 4;                   
            let dash_text = if dash_maxed {                      
                "7: Extra dash (MAX)".to_string()                
            } else {                                              
                format!("7: Extra dash +1 ({}/4)", max_dashes)     
            };                                                 
            centered(                                           
                &dash_text,                                     
                center_y + 120.0,                              
                24,                                              
                if dash_maxed { GRAY } else { WHITE },           
            );                                                  
            centered("Press 1-7 to choose", center_y + 156.0, 20, LIGHTGRAY); 
        }
        Screen::GameOver | Screen::Victory => {
            if game.screen() == Screen::Victory {
                centered("VICTORY!", center_y - 70.0, 48, GOLD);
            } else {
                centered("Game Over", center_y - 70.0, 48, RED);
            }
            let timer = format!("Survived: {:.1}s", game.elapsed());
            centered(&timer, center_y - 20.0, 26, WHITE);
            let defeated = format!("Enemies defeated: {}", game.defeated());
            centered(&defeated, center_y + 15.0, 26, WHITE);
            centered("Enter: Restart", center_y + 65.0, 22, LIGHTGRAY);
            centered("Esc: Main Menu", center_y + 95.0, 22, LIGHTGRAY);
        }
    }
}

// Procedural campus-themed silhouettes; can be replaced with animated texture assets later.
fn draw_attack_warning(enemy: &dyn crate::game::enemy::Enemy, elapsed: f32) {
    use crate::game::enemy_attacks::AttackCue;
    let Some(cue) = enemy.attack_cue() else {
        return;
    };
    let progress = enemy.warning_progress().clamp(0.0, 1.0);
    let pulse = (elapsed * 17.0).sin() * 0.5 + 0.5;
    let color = Color::new(1.0, 0.47, 0.12, 0.26 + pulse * 0.22 + progress * 0.20);
    let pos = enemy.position();
    let r = enemy.kind().radius().max(16.0);
    // A small local tell only. Never display the direction or destination of a dash.
    draw_ellipse(pos.x, pos.y + r * 0.70, r * 0.68, r * 0.16, 0.0, color);
    if let AttackCue::Ring { center, radius } = cue {
        // Preserve the actual area-of-effect warning, not a movement path.
        if progress > 0.45 {
            draw_circle_lines(center.x, center.y, radius, 1.5, color);
        }
    }
}

struct CampusSprite {
    base: Vec2,
    r: f32,
    facing: f32,
}
impl CampusSprite {
    fn p(&self, x: f32, y: f32) -> Vec2 {
        self.base + vec2(x * self.facing, y) * self.r
    }
    fn oval(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let p = self.p(x, y);
        draw_ellipse(p.x, p.y, w * self.r, h * self.r, 0.0, c);
    }
    fn circle(&self, x: f32, y: f32, r: f32, c: Color) {
        let p = self.p(x, y);
        draw_circle(p.x, p.y, r * self.r, c);
    }
    fn line(&self, x: f32, y: f32, xx: f32, yy: f32, w: f32, c: Color) {
        let p = self.p(x, y);
        let q = self.p(xx, yy);
        draw_line(p.x, p.y, q.x, q.y, (w * self.r).max(1.0), c);
    }
    fn tri(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
        draw_triangle(self.p(a.0, a.1), self.p(b.0, b.1), self.p(c.0, c.1), color);
    }
}

fn draw_campus_enemy(kind: EnemyKind, pos: Vec2, r: f32, visual: crate::game::enemy::EnemyVisual) {
    let r = r.max(16.0);
    use EnemyKind::*;
    let ink = Color::from_rgba(42, 34, 33, 255);
    let fur = Color::from_rgba(116, 76, 47, 255);
    let light_fur = Color::from_rgba(168, 115, 66, 255);
    let cream = Color::from_rgba(218, 190, 151, 255);
    let steel = Color::from_rgba(88, 101, 112, 255);
    let navy = Color::from_rgba(40, 61, 92, 255);
    let red = Color::from_rgba(167, 39, 50, 255);
    let phase = visual.stride;
    let gait = if visual.moving {
        phase.sin() * 0.25
    } else {
        0.0
    };
    let lift = visual.lift.clamp(0.0, 1.0) * r * 0.8;
    let facing = if visual.facing < 0.0 { -1.0 } else { 1.0 };
    // Contact shadow stays on the ground even during a pounce.
    draw_ellipse(
        pos.x,
        pos.y + r * 0.75,
        r * (0.94 - lift / r * 0.23),
        r * 0.27,
        0.0,
        Color::new(0.09, 0.10, 0.07, 0.33 - lift / r * 0.12),
    );
    if visual.moving && lift < r * 0.1 && phase.sin() > 0.30 {
        for i in 0..3 {
            let a = i as f32;
            draw_circle(
                pos.x - facing * r * (0.82 + a * 0.24),
                pos.y + r * (0.72 + a * 0.06),
                r * (0.10 + a * 0.035),
                Color::new(0.76, 0.66, 0.42, 0.15),
            );
        }
    }
    let s = CampusSprite {
        base: pos - vec2(0.0, lift),
        r,
        facing,
    };
    let animal_legs = |s: &CampusSprite, body: Color, long: bool| {
        let end = if long { 0.81 } else { 0.73 };
        for (x, step) in [(-0.62, -gait), (0.53, gait)] {
            s.line(x, 0.17, x + step, end - 0.1, 0.14, ink);
            s.oval(x + step, end, 0.15, 0.09, ink);
        }
        for (x, step) in [(-0.41, gait), (0.36, -gait)] {
            s.line(x, 0.10, x + step * 0.50, 0.49, 0.25, body);
            s.line(x + step * 0.50, 0.49, x + step, end - 0.07, 0.13, body);
            s.oval(x + step, end, 0.16, 0.10, ink);
        }
    };
    match kind {
        Moose | MooseBoss => {
            animal_legs(&s, fur, true);
            s.oval(-0.26, -0.07, 0.90, 0.50, ink);
            s.oval(-0.26, -0.10, 0.83, 0.43, fur);
            s.oval(-0.37, -0.23, 0.61, 0.20, light_fur);
            s.oval(0.35, -0.26, 0.47, 0.64, ink);
            s.oval(0.34, -0.29, 0.40, 0.57, fur);
            s.oval(0.77, -0.54, 0.50, 0.34, ink);
            s.oval(0.77, -0.55, 0.43, 0.28, light_fur);
            s.oval(1.06, -0.35, 0.26, 0.23, fur);
            s.oval(1.15, -0.37, 0.14, 0.08, ink);
            s.tri((0.45, -0.68), (0.13, -0.99), (0.67, -0.78), fur);
            for dx in [-0.12, 0.18] {
                s.line(0.55 + dx, -0.75, 0.36 + dx, -1.13, 0.10, cream);
                s.line(0.36 + dx, -1.13, 0.07 + dx, -1.41, 0.12, cream);
                s.line(0.36 + dx, -1.13, 0.54 + dx, -1.45, 0.09, cream);
                s.line(0.23 + dx, -1.24, -0.03 + dx, -1.21, 0.09, cream);
                s.line(0.54 + dx, -1.45, 0.70 + dx, -1.53, 0.07, cream);
            }
            s.circle(0.89, -0.62, 0.07, ink);
            s.circle(0.91, -0.64, 0.025, WHITE);
        }
        Bear | BearBoss => {
            let coat = if kind.is_boss() {
                Color::from_rgba(86, 61, 48, 255)
            } else {
                fur
            };
            animal_legs(&s, coat, false);
            s.oval(-0.29, -0.09, 0.87, 0.60, ink);
            s.oval(-0.29, -0.12, 0.80, 0.53, coat);
            s.oval(-0.36, -0.32, 0.56, 0.23, light_fur);
            s.circle(0.46, -0.62, 0.22, ink);
            s.circle(0.46, -0.62, 0.16, light_fur);
            s.circle(0.81, -0.61, 0.18, ink);
            s.oval(0.57, -0.25, 0.51, 0.48, ink);
            s.oval(0.57, -0.27, 0.44, 0.41, coat);
            s.oval(0.86, -0.09, 0.31, 0.23, cream);
            s.circle(1.04, -0.14, 0.13, ink);
            s.circle(0.78, -0.40, 0.065, ink);
            s.circle(0.80, -0.42, 0.025, WHITE);
            s.line(0.15, 0.18, 0.30 + gait, 0.68, 0.28, coat);
            for i in 0..3 {
                s.line(
                    0.18 + i as f32 * 0.10 + gait,
                    0.65,
                    0.22 + i as f32 * 0.10 + gait,
                    0.76,
                    0.04,
                    cream,
                );
            }
        }
        Husky | HuskyBoss => {
            // A bipedal costumed mascot, not a quadruped animal.
            let jersey = Color::from_rgba(92, 48, 140, 255);
            let gold = Color::from_rgba(231, 190, 72, 255);
            let step = gait * 1.6;
            for (x, d) in [(-0.27, step), (0.27, -step)] {
                s.line(x, 0.10, x + d, 0.65, 0.28, steel);
                s.oval(x + d + 0.09, 0.70, 0.23, 0.13, ink);
                s.oval(x + d + 0.09, 0.68, 0.18, 0.07, WHITE);
            }
            let claw_lunge = visual.lift > 0.015;
            if claw_lunge {
                for (x, y) in [(0.86, -0.48), (0.93, -0.04)] {
                    s.line(0.24, -0.35, x, y, 0.28, jersey);
                    s.oval(x, y, 0.22, 0.17, WHITE);
                    for k in 0..3 {
                        let yy = y - 0.13 + k as f32 * 0.12;
                        s.tri(
                            (x + 0.09, yy - 0.04),
                            (x + 0.44, yy - 0.08),
                            (x + 0.10, yy + 0.07),
                            cream,
                        );
                    }
                }
                // Local curved slash marks, only while the mascot is airborne; no destination lines.
                for k in 0..3 {
                    let y = -0.60 + k as f32 * 0.20;
                    s.tri(
                        (0.91, y),
                        (1.55, y + 0.12),
                        (1.13, y + 0.22),
                        Color::new(1.0, 0.88, 0.68, 0.72),
                    );
                }
            } else {
                s.line(-0.42, -0.33, -0.63 - step, 0.02, 0.26, jersey);
                s.circle(-0.63 - step, 0.02, 0.15, WHITE);
                s.line(0.42, -0.33, 0.63 + step, 0.02, 0.26, jersey);
                s.circle(0.63 + step, 0.02, 0.15, WHITE);
            }
            s.oval(0.0, -0.19, 0.52, 0.55, ink);
            s.oval(0.0, -0.20, 0.46, 0.49, jersey);
            s.line(-0.40, 0.12, 0.40, 0.12, 0.08, gold);
            let badge = s.p(0.0, -0.17);
            draw_text("W", badge.x - r * 0.20, badge.y + r * 0.13, r * 0.48, gold);
            s.tri((-0.37, -0.98), (-0.45, -1.55), (-0.05, -1.12), ink);
            s.tri((0.12, -1.12), (0.48, -1.55), (0.49, -0.93), ink);
            s.tri((-0.32, -1.06), (-0.40, -1.36), (-0.13, -1.13), cream);
            s.tri((0.23, -1.12), (0.42, -1.35), (0.41, -1.04), cream);
            s.oval(0.0, -0.91, 0.55, 0.49, ink);
            s.oval(0.0, -0.91, 0.49, 0.43, steel);
            s.oval(-0.19, -0.80, 0.23, 0.25, WHITE);
            s.oval(0.22, -0.80, 0.24, 0.25, WHITE);
            s.oval(0.15, -0.70, 0.29, 0.16, WHITE);
            s.circle(0.32, -0.72, 0.105, ink);
            s.circle(-0.16, -0.91, 0.085, SKYBLUE);
            s.circle(0.19, -0.91, 0.085, SKYBLUE);
            s.circle(-0.13, -0.91, 0.043, ink);
            s.circle(0.22, -0.91, 0.043, ink);
            s.line(-0.10, -0.65, 0.15, -0.61, 0.045, ink);
            if kind.is_boss() {
                s.oval(0.0, -1.36, 0.34, 0.10, gold);
            }
        }
        Squirrel => {
            s.oval(-0.70, -0.42, 0.46, 0.78, ink);
            s.oval(-0.72, -0.43, 0.40, 0.70, light_fur);
            s.oval(-0.77, -0.55, 0.25, 0.45, fur);
            animal_legs(&s, fur, false);
            s.oval(-0.06, 0.02, 0.64, 0.45, ink);
            s.oval(-0.06, 0.0, 0.58, 0.40, light_fur);
            s.oval(0.16, 0.17, 0.36, 0.25, cream);
            s.circle(0.52, -0.49, 0.20, fur);
            s.circle(0.52, -0.49, 0.12, cream);
            s.oval(0.55, -0.22, 0.42, 0.34, ink);
            s.oval(0.55, -0.24, 0.36, 0.29, light_fur);
            s.circle(0.72, -0.29, 0.08, ink);
            s.circle(0.74, -0.31, 0.025, WHITE);
            s.circle(0.90, -0.14, 0.07, ink);
        }
        WsuPolice | FratGuy | Police | ScooterRider | PoliceBoss | ScooterBoss => {
            let scooter = matches!(kind, ScooterRider | ScooterBoss);
            let shirt = if scooter { red } else { navy };
            if scooter {
                for x in [-0.73, 0.78] {
                    s.circle(x, 0.65, 0.22, ink);
                    s.circle(x, 0.65, 0.11, steel);
                }
                s.line(-0.72, 0.53, 0.77, 0.53, 0.13, steel);
                s.line(0.71, 0.55, 0.57, -0.40, 0.09, ink);
                s.line(0.40, -0.40, 0.84, -0.40, 0.11, steel);
            }
            let step = if scooter { 0.0 } else { gait };
            for (x, d) in [(-0.28, step), (0.27, -step)] {
                s.line(x, 0.17, x + d, 0.63, 0.25, navy);
                s.oval(x + d + 0.08, 0.69, 0.20, 0.11, ink);
            }
            s.oval(0.0, -0.15, 0.54, 0.57, ink);
            s.oval(0.0, -0.17, 0.47, 0.49, shirt);
            s.line(-0.35, -0.28, -0.43 + step, 0.16, 0.20, shirt);
            s.line(
                0.34,
                -0.28,
                if scooter { 0.62 } else { 0.42 - step },
                if scooter { -0.39 } else { 0.17 },
                0.20,
                shirt,
            );
            s.circle(0.0, -0.75, 0.37, ink);
            s.circle(0.02, -0.74, 0.31, cream);
            s.circle(0.17, -0.73, 0.045, ink);
            s.oval(0.0, -0.93, 0.37, 0.18, if scooter { steel } else { navy });
            s.line(-0.31, -0.84, 0.42, -0.84, 0.11, ink);
            if !scooter {
                s.circle(0.22, -0.13, 0.10, GOLD);
                s.line(-0.40, 0.18, 0.40, 0.18, 0.09, ink);
            }
        }
        Coyote | WildBoar => {
            let coat = if kind == Coyote {
                stage_color(174, 139, 91)
            } else {
                stage_color(104, 75, 60)
            };
            animal_legs(&s, coat, false);
            s.oval(-0.20, 0.0, 0.84, 0.45, ink);
            s.oval(-0.20, -0.04, 0.78, 0.40, coat);
            s.oval(0.60, -0.27, 0.48, 0.36, coat);
            s.oval(
                0.96,
                -0.12,
                0.32,
                0.19,
                if kind == Coyote { cream } else { PINK },
            );
            s.tri((0.32, -0.52), (0.25, -1.04), (0.62, -0.56), coat);
            s.tri((0.60, -0.55), (0.79, -0.96), (0.89, -0.47), coat);
            s.circle(0.72, -0.34, 0.07, ink);
            s.circle(1.12, -0.13, 0.085, ink);
            s.line(-0.83, -0.04, -1.26, -0.3, 0.18, coat);
            if kind == WildBoar {
                s.tri((0.96, 0.06), (1.16, -0.09), (1.10, 0.16), cream);
            }
        }
        Raven | StreetPigeon => {
            let coat = if kind == Raven {
                stage_color(38, 43, 53)
            } else {
                stage_color(107, 121, 132)
            };
            let flap = (phase * 1.8).sin() * 0.45;
            s.tri((-0.18, -0.15), (-1.15, -0.75 - flap), (-0.55, 0.35), coat);
            s.tri((0.15, -0.12), (0.58, -0.83 + flap), (0.65, 0.25), coat);
            s.oval(0.0, -0.14, 0.56, 0.34, ink);
            s.oval(0.0, -0.16, 0.50, 0.28, coat);
            s.circle(0.50, -0.28, 0.26, coat);
            s.tri((0.64, -0.31), (1.0, -0.23), (0.65, -0.12), GOLD);
            s.circle(0.55, -0.34, 0.055, RED);
        }
        Tumbleweed => {
            s.circle(0.0, 0.0, 0.82, stage_color(155, 118, 63));
            for i in 0..15 {
                let a = i as f32 * 0.419 + phase;
                let b = a + 2.1;
                s.line(
                    a.cos() * 0.88,
                    a.sin() * 0.88,
                    b.cos() * 0.67,
                    b.sin() * 0.67,
                    0.075,
                    cream,
                );
            }
            s.circle(0.16, -0.18, 0.10, ink);
            s.circle(0.45, -0.18, 0.10, ink);
        }
        Scarecrow | RivalMascot | MascotBoss => {
            let coat = if kind == Scarecrow {
                stage_color(146, 108, 52)
            } else {
                stage_color(121, 38, 49)
            };
            s.line(0.0, 0.18, -0.32 + gait, 0.78, 0.24, ink);
            s.line(0.0, 0.18, 0.32 - gait, 0.78, 0.24, ink);
            s.oval(0.0, -0.15, 0.55, 0.57, ink);
            s.oval(0.0, -0.15, 0.47, 0.49, coat);
            s.line(-0.38, -0.3, -0.93, -0.19 - gait, 0.20, coat);
            s.line(0.38, -0.3, 0.93, -0.19 + gait, 0.20, coat);
            s.circle(0.0, -0.77, 0.36, cream);
            s.circle(-0.12, -0.79, 0.07, ink);
            s.circle(0.15, -0.79, 0.07, ink);
            s.line(-0.18, -0.62, 0.18, -0.62, 0.06, ink);
            s.oval(0.0, -1.0, 0.55, 0.12, ink);
            s.oval(0.0, -1.10, 0.30, 0.18, coat);
            if kind == Scarecrow {
                for x in [-0.85, 0.85] {
                    s.line(x, -0.26, x * 1.26, -0.36, 0.09, GOLD);
                }
            }
        }
        RunawayCart | CartBoss | HarvestReaper => {
            let machine = kind == HarvestReaper;
            for x in [-0.66, 0.64] {
                s.circle(x, 0.57, 0.29, ink);
                s.circle(x, 0.57, 0.13, steel);
            }
            s.oval(-0.07, -0.14, 0.92, 0.56, ink);
            s.oval(-0.07, -0.17, 0.84, 0.48, if machine { GOLD } else { steel });
            for i in 0..5 {
                let x = -0.61 + i as f32 * 0.28;
                s.line(x, -0.43, x, 0.25, 0.06, ink);
            }
            s.oval(0.63, -0.43, 0.26, 0.21, RED);
            if machine {
                s.line(0.82, -0.28, 1.13, 0.48, 0.18, steel);
                for i in 0..6 {
                    s.line(
                        1.02,
                        -0.26 + i as f32 * 0.14,
                        1.35,
                        -0.28 + i as f32 * 0.14,
                        0.08,
                        cream,
                    );
                }
            } else {
                s.line(-0.81, -0.31, -1.04, -0.67, 0.10, ink);
            }
        }
        BeerCan | KegKing => {
            let wobble = if visual.moving {
                phase.sin() * 0.08
            } else {
                0.0
            };
            let can = if kind.is_boss() { red } else { GOLD };
            let top = s.p(wobble, -0.79);
            let bottom = s.p(-wobble, 0.67);
            draw_line(top.x, top.y, bottom.x, bottom.y, r * 1.30, ink);
            draw_line(top.x, top.y, bottom.x, bottom.y, r * 1.13, can);
            s.oval(wobble, -0.79, 0.61, 0.19, ink);
            s.oval(wobble, -0.82, 0.55, 0.14, LIGHTGRAY);
            s.oval(wobble, -0.82, 0.18, 0.065, steel);
            s.oval(-wobble, 0.67, 0.58, 0.14, steel);
            s.oval(0.0, 0.02, 0.56, 0.38, cream);
            s.line(
                -0.36,
                -0.28,
                -0.36,
                0.36,
                0.08,
                Color::new(1.0, 1.0, 1.0, 0.42),
            );
            s.line(-0.23, -0.06, -0.03, 0.02, 0.09, ink);
            s.line(0.23, -0.06, 0.03, 0.02, 0.09, ink);
            s.oval(0.0, 0.19, 0.17, 0.07, ink);
            if kind.is_boss() {
                for x in [-0.40, 0.0, 0.40] {
                    s.tri((x - 0.13, -0.9), (x, -1.2), (x + 0.13, -0.9), GOLD);
                }
            }
        }
    }
    if kind.is_boss() {
        draw_ellipse(
            pos.x,
            pos.y + r * 0.79,
            r * 1.07,
            r * 0.34,
            0.0,
            Color::new(0.92, 0.53, 0.12, 0.23),
        );
    }
}

fn fx_line(a: Vec2, b: Vec2, width: f32, color: Color) {
    draw_line(a.x, a.y, b.x, b.y, width, color);
}

fn fx_dir(angle: f32) -> Vec2 {
    vec2(angle.cos(), angle.sin())
}

fn fx_normal(v: Vec2) -> Vec2 {
    vec2(-v.y, v.x)
}

fn fx_segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let v = b - a;
    let t = ((p - a).dot(v) / v.length_squared().max(0.001)).clamp(0.0, 1.0);
    p.distance(a + v * t)
}

fn fx_field_gold(world: &WorldMap, p: Vec2) -> bool {
    crate::game::stage::wheat(world.stage(), p)
}

fn draw_reactive_grass(game: &Game, world: &WorldMap, view: Rect) {
    let size = world.size();
    let scenery = world.obstacles();
    let spacing = 25.0;
    let start_x = ((view.x.max(0.0) / spacing).floor() as i32).max(0);
    let start_y = ((view.y.max(0.0) / spacing).floor() as i32).max(0);
    let end_x = (((view.x + view.w).min(size.x) / spacing).ceil() as i32).max(start_x);
    let end_y = (((view.y + view.h).min(size.y) / spacing).ceil() as i32).max(start_y);
    let slash = game.arsenal().scythe_effect();
    let thrust: Vec<_> = game.arsenal().pitchfork_effects().collect();
    let returning = game.arsenal().boomerang_effect();
    let clock = game.elapsed();
    for iy in start_y..end_y {
        for ix in start_x..end_x {
            let seed = (ix as u32).wrapping_mul(374761393) ^ (iy as u32).wrapping_mul(668265263);
            let seed = seed.wrapping_mul(1274126177);
            let p = vec2(
                ix as f32 * spacing + 4.0 + (seed % 17) as f32,
                iy as f32 * spacing + 4.0 + ((seed >> 9) % 17) as f32,
            );
            if p.x >= size.x || p.y >= size.y || !crate::game::stage::grass(world.stage(), p) {
                continue;
            }
            if scenery.iter().any(|o| {
                p.x >= o.bounds.x - 3.0
                    && p.x <= o.bounds.x + o.bounds.w + 3.0
                    && p.y >= o.bounds.y - 3.0
                    && p.y <= o.bounds.y + o.bounds.h + 3.0
            }) {
                continue;
            }
            let mut bend = vec2((clock * 1.7 + p.x * 0.04 + p.y * 0.03).sin() * 1.2, 0.0);
            if let Some((center, t)) = slash {
                let d = p - center;
                let wave = 15.0 + 85.0 * t;
                let force = (1.0 - (d.length() - wave).abs() / 27.0).max(0.0) * (1.0 - t);
                bend += (d.normalize_or_zero() + fx_normal(d.normalize_or_zero()) * 0.65)
                    * 13.0
                    * force;
            }
            for &(from, to, t) in &thrust {
                let force = (1.0 - fx_segment_distance(p, from, to) / 26.0).max(0.0) * (1.0 - t);
                bend += (to - from).normalize_or_zero() * 10.0 * force;
            }
            if let Some((pos, dir, trail)) = returning {
                let force = (1.0 - fx_segment_distance(p, pos - dir * trail, pos) / 25.0).max(0.0);
                bend += (dir + fx_normal(dir) * 0.4) * 8.0 * force;
            }
            bend = bend.clamp_length_max(14.0);
            let h = 4.5 + ((seed >> 16) % 5) as f32;
            let gold = fx_field_gold(world, p);
            let dark = if gold {
                Color::new(0.34, 0.26, 0.08, 0.48)
            } else {
                Color::new(0.10, 0.24, 0.08, 0.43)
            };
            let light = if gold {
                Color::new(0.95, 0.80, 0.37, 0.65)
            } else {
                Color::new(0.65, 0.77, 0.31, 0.58)
            };
            for side in [-1.0f32, 1.0] {
                let base = p + vec2(side * 1.7, 0.0);
                let tip = base + vec2(side * 3.0, -h) + bend;
                fx_line(base, tip, 1.3, dark);
                fx_line(base.lerp(tip, 0.48), tip, 0.9, light);
                if gold {
                    draw_ellipse(tip.x, tip.y, 1.25, 2.2, side * 18.0, light);
                }
            }
        }
    }
}

fn draw_weapon_ground(game: &Game) {
    let a = game.arsenal();
    if let Some((center, t)) = a.scythe_effect() {
        let r = 15.0 + 78.0 * t;
        let alpha = (1.0 - t) * 0.27;
        draw_circle_lines(
            center.x,
            center.y,
            r,
            2.2,
            Color::new(0.93, 0.88, 0.61, alpha),
        );
        for i in 0..14 {
            let angle = i as f32 * std::f32::consts::TAU / 14.0 + t * 0.4;
            let d = fx_dir(angle);
            let p = center + d * r;
            fx_line(
                p - d * 6.0,
                p + fx_normal(d) * 7.0,
                1.5,
                Color::new(0.98, 0.85, 0.46, alpha),
            );
        }
    }
    for (from, to, t) in a.pitchfork_effects() {
        let dir = (to - from).try_normalize().unwrap_or(Vec2::X);
        let n = fx_normal(dir);
        let tip = to;
        for side in [-1.0f32, 1.0] {
            fx_line(
                from + n * side * 8.0,
                tip + n * side * 4.0,
                1.8,
                Color::new(0.91, 0.80, 0.53, (1.0 - t) * 0.32),
            );
        }
        for i in 0..5 {
            let p = tip + dir * (i as f32 * 3.0 * t) + n * ((i as f32 - 2.0) * 4.0 * t);
            draw_circle(
                p.x,
                p.y,
                1.0 + (1.0 - t) * 1.5,
                Color::new(0.78, 0.63, 0.36, (1.0 - t) * 0.45),
            );
        }
    }
    if let Some((pos, dir, trail)) = a.boomerang_effect() {
        for i in 0..5 {
            let k = i as f32 / 5.0;
            let p = pos - dir * (trail * k);
            draw_ellipse(
                p.x,
                p.y + 6.0,
                5.0 * (1.0 - k) + 1.0,
                2.0,
                0.0,
                Color::new(0.12, 0.14, 0.06, 0.13 * (1.0 - k)),
            );
        }
    }
}

fn draw_glowing_gem(gem: &crate::game::enemy::ExperienceGem, time: f32) {
    let base = gem.position;
    let phase = base.x * 0.071 + base.y * 0.039;
    let pulse = (time * 5.0 + phase).sin() * 0.5 + 0.5;
    let opacity = if gem.remaining < 5.0 {
        (gem.remaining / 5.0).clamp(0.0, 1.0) * (0.50 + 0.50 * pulse)
    } else {
        1.0
    };
    let lift = 4.0 + 2.4 * (time * 4.6 + phase).sin();
    let pos = base - vec2(0.0, lift);
    let radius = crate::game::enemy::ExperienceGem::RADIUS
        * if gem.value >= 25 {
            1.35
        } else if gem.value > 1 {
            1.1
        } else {
            1.0
        };
    let (r, g, b): (f32, f32, f32) = if gem.value >= 25 {
        (1.0, 0.24, 0.24)
    } else if gem.value > 1 {
        (0.27, 1.0, 0.38)
    } else {
        (0.20, 0.62, 1.0)
    };
    draw_ellipse(
        base.x,
        base.y + 2.0,
        radius * 0.95,
        radius * 0.35,
        0.0,
        Color::new(0.07, 0.09, 0.08, 0.35 * opacity),
    );
    for i in (1..=3).rev() {
        let glow = radius + (i as f32) * 2.8 + pulse * 1.6;
        draw_circle(pos.x, pos.y, glow, Color::new(r, g, b, 0.055 * opacity));
    }
    let top = pos - vec2(0.0, radius * 1.15);
    let left = pos - vec2(radius * 0.80, 0.0);
    let right = pos + vec2(radius * 0.80, 0.0);
    let bottom = pos + vec2(0.0, radius * 1.15);
    draw_triangle(
        top,
        left,
        pos,
        Color::new(
            (r + 0.35).min(1.0),
            (g + 0.35).min(1.0),
            (b + 0.35).min(1.0),
            opacity,
        ),
    );
    draw_triangle(top, pos, right, Color::new(r, g, b, opacity));
    draw_triangle(
        left,
        bottom,
        pos,
        Color::new(r * 0.72, g * 0.72, b * 0.82, opacity),
    );
    draw_triangle(
        pos,
        bottom,
        right,
        Color::new(r * 0.47, g * 0.55, b * 0.70, opacity),
    );
    fx_line(top, left, 0.9, Color::new(0.93, 0.98, 1.0, 0.8 * opacity));
    fx_line(top, right, 0.9, Color::new(0.93, 0.98, 1.0, 0.55 * opacity));
    if pulse > 0.79 {
        let s = pos + vec2(radius * 0.68, -radius * 0.65);
        fx_line(
            s - Vec2::X * 2.0,
            s + Vec2::X * 2.0,
            1.0,
            Color::new(1.0, 1.0, 1.0, opacity),
        );
        fx_line(
            s - Vec2::Y * 2.0,
            s + Vec2::Y * 2.0,
            1.0,
            Color::new(1.0, 1.0, 1.0, opacity),
        );
    }
}

fn draw_scythe(_game: &Game, center: Vec2, t: f32) {
    let angle = -std::f32::consts::FRAC_PI_2 + t * std::f32::consts::TAU;
    let dir = fx_dir(angle);
    let side = fx_normal(dir);
    // Tapered crescent trails around the original damage radius.
    for layer in 0..2 {
        let width = if layer == 0 { 13.0 } else { 4.0 };
        for i in 0..20 {
            let k = i as f32 / 20.0;
            let a = angle - 2.5 * k;
            let b = angle - 2.5 * (k + 0.05);
            let radius = 82.0 + layer as f32 * 6.0;
            let x = center + fx_dir(a) * radius;
            let y = center + fx_dir(b) * radius;
            let alpha = (1.0 - k) * (1.0 - t * 0.72);
            let color = if layer == 0 {
                Color::new(0.73, 0.91, 0.76, alpha * 0.48)
            } else {
                Color::new(0.97, 1.0, 0.89, alpha * 0.92)
            };
            fx_line(x, y, width * (1.0 - k).max(0.15), color);
        }
    }
    let grip = center + dir * 8.0;
    let heel = grip - dir * 7.0;
    let head = grip + dir * 57.0;
    fx_line(
        heel + vec2(1.0, 2.0),
        head + vec2(1.0, 2.0),
        5.0,
        Color::new(0.09, 0.08, 0.04, 0.38),
    );
    fx_line(heel, head, 4.2, Color::from_rgba(86, 55, 29, 255));
    fx_line(
        heel - side,
        head - side,
        1.4,
        Color::from_rgba(206, 156, 82, 255),
    );
    fx_line(
        head - dir * 8.0,
        head + dir * 2.0,
        6.0,
        Color::from_rgba(101, 108, 109, 255),
    );
    let mut outer = head;
    let mut inner = head - dir * 6.0;
    for i in 1..=13 {
        let k = i as f32 / 13.0;
        let o =
            head + dir * (8.0 * (std::f32::consts::PI * k).sin() - 10.0 * k) + side * (29.0 * k);
        let n = o - dir * (8.0 * (1.0 - k));
        draw_triangle(outer, o, n, Color::from_rgba(186, 207, 209, 255));
        draw_triangle(outer, n, inner, Color::from_rgba(106, 135, 140, 255));
        fx_line(outer, o, 1.3, Color::from_rgba(244, 252, 249, 255));
        outer = o;
        inner = n;
    }
}

fn draw_pitchfork(from: Vec2, to: Vec2, t: f32) {
    let dir = (to - from).try_normalize().unwrap_or(Vec2::X);
    let side = fx_normal(dir);
    let fade = (1.0 - t).clamp(0.0, 1.0).max(0.3);
    for i in 0..7 {
        let k = i as f32 / 7.0;
        let a = to - dir * (42.0 * k);
        let b = to - dir * (42.0 * (k + 0.14));
        fx_line(
            a,
            b,
            4.5 * (1.0 - k),
            Color::new(1.0, 0.86, 0.52, 0.45 * (1.0 - k) * fade),
        );
    }
    let head = to - dir * 12.0;
    let heel = to - dir * 49.0;
    let tip = to;
    let metal = stage_color(183, 200, 203);
    draw_ellipse(
        to.x,
        to.y + 8.0,
        21.0,
        3.5,
        0.0,
        Color::new(0.08, 0.10, 0.08, 0.24),
    );
    fx_line(heel, head, 4.6, stage_color(92, 56, 30));
    fx_line(heel - side, head - side, 1.2, stage_color(218, 162, 91));
    fx_line(head - side * 8.0, head + side * 8.0, 3.4, metal);
    for i in [-1.0f32, 0.0, 1.0] {
        let a = head + side * i * 8.0;
        let b = tip + side * i * 8.0;
        fx_line(a, b - dir * 3.0, 2.6, metal);
        draw_triangle(
            b,
            b - dir * 5.0 + side * 1.8,
            b - dir * 5.0 - side * 1.8,
            WHITE,
        );
    }
}

fn draw_boomerang(pos: Vec2, dir: Vec2, trail: f32, time: f32) {
    let n = fx_normal(dir);
    for i in 0..8 {
        let k = i as f32 / 8.0;
        let a = pos - dir * (trail * k) + n * (k * 3.0);
        let b = pos - dir * (trail * (k + 0.125)) + n * ((k + 0.125) * 3.0);
        fx_line(
            a,
            b,
            4.0 * (1.0 - k).max(0.15),
            Color::new(1.0, 0.81, 0.39, 0.50 * (1.0 - k)),
        );
    }
    let angle = time * 19.0;
    let p = pos - vec2(0.0, 6.0);
    let f = fx_dir(angle);
    let s = fx_normal(f);
    let bend = p - f * 3.0;
    let a = p + f * 6.0 + s * 10.0;
    let b = p + f * 6.0 - s * 10.0;
    let inner = p + f * 3.0;
    draw_triangle(bend, a, inner, Color::from_rgba(162, 91, 34, 255));
    draw_triangle(bend, inner, b, Color::from_rgba(125, 61, 26, 255));
    fx_line(bend, a, 3.0, Color::from_rgba(201, 136, 65, 255));
    fx_line(bend, b, 3.0, Color::from_rgba(201, 136, 65, 255));
    fx_line(
        a.lerp(bend, 0.28),
        a,
        2.8,
        Color::from_rgba(241, 211, 140, 255),
    );
    fx_line(
        b.lerp(bend, 0.28),
        b,
        2.8,
        Color::from_rgba(241, 211, 140, 255),
    );
}

fn centered(text: &str, y: f32, size: u16, color: Color) {
    let width = measure_text(text, None, size, 1.0).width;
    draw_text(
        text,
        (screen_width() - width) * 0.5,
        y,
        f32::from(size),
        color,
    );
}

fn draw_ring_arc(center: Vec2, radius: f32, start: f32, end: f32, thickness: f32, color: Color) {
    let span = end - start;
    if span <= 0.001 {
        return;
    }
    let steps = (span * 12.0).ceil().max(4.0) as usize;
    let mut prev = center + fx_dir(start) * radius;
    for i in 1..=steps {
        let a = start + span * (i as f32 / steps as f32);
        let next = center + fx_dir(a) * radius;
        draw_line(prev.x, prev.y, next.x, next.y, thickness, color);
        prev = next;
    }
}

fn draw_dash_ring(center: Vec2, status: ([bool; 4], u8, Option<usize>, f32), is_dashing: bool) {
    let (slots, max_dashes, charging_slot, progress) = status;
    if max_dashes == 0 {
        return;
    }
    let radius = PLAYER_RADIUS + 7.5;
    let sector = std::f32::consts::TAU / f32::from(max_dashes);
    let gap = if max_dashes == 1 { 0.0 } else { 0.18 };
    let offset = -std::f32::consts::FRAC_PI_2;
    let track = Color::new(0.10, 0.12, 0.14, 0.55);
    let ready = if is_dashing {
        Color::new(1.0, 1.0, 1.0, 0.95)
    } else {
        Color::new(1.0, 0.82, 0.22, 0.95)
    };
    let charging = Color::new(1.0, 0.58, 0.15, 0.65);
    for i in 0..usize::from(max_dashes) {
        let a0 = offset + i as f32 * sector + gap * 0.5;
        let a1 = offset + (i + 1) as f32 * sector - gap * 0.5;
        draw_ring_arc(center, radius, a0, a1, 2.6, track);
        if slots[i] {
            draw_ring_arc(center, radius, a0, a1, 3.0, ready);
        } else if charging_slot == Some(i) && progress > 0.0 {
            let fill_end = a0 + (a1 - a0) * progress;
            draw_ring_arc(center, radius, a0, fill_end, 2.8, charging);
        }
    }
}

fn draw_damage_flash(alpha: f32) {
    if alpha <= 0.001 {
        return;
    }
    // Slight curve so the hit punches immediately and fades smoothly over 1s.
    let fade = alpha * alpha.sqrt();
    let w = screen_width();
    let h = screen_height();

    // Subtle full-screen crimson wash
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.75, 0.04, 0.06, 0.22 * fade));

    // Layered border vignette for a stronger blood-edge feel
    let layers = 6;
    let max_thickness = w.min(h) * 0.14;
    for i in 0..layers {
        let t = (i + 1) as f32 / layers as f32;
        let thickness = max_thickness * t;
        let layer_alpha = 0.075 * (1.0 - t * 0.65) * fade;
        let color = Color::new(0.68, 0.02, 0.05, layer_alpha);
        draw_rectangle(0.0, 0.0, w, thickness, color);
        draw_rectangle(0.0, h - thickness, w, thickness, color);
        draw_rectangle(0.0, thickness, thickness, (h - thickness * 2.0).max(0.0), color);
        draw_rectangle(
            w - thickness,
            thickness,
            thickness,
            (h - thickness * 2.0).max(0.0),
            color,
        );
    }
}

fn draw_campus_hostile_projectile(shot: &crate::game::enemy_attacks::HostileShot, time: f32) {
    use crate::game::enemy_attacks::ShotKind::*;
    let p = shot.position;
    let d = shot.heading();
    let n = vec2(-d.y, d.x);
    let at = |x: f32, y: f32| p + d * x + n * y;
    let line = |a: Vec2, b: Vec2, w: f32, c: Color| draw_line(a.x, a.y, b.x, b.y, w, c);
    let dot = |a: Vec2, r: f32, c: Color| draw_circle(a.x, a.y, r, c);
    let color = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    line(
        at(-23.0, 0.0),
        at(-8.0, 0.0),
        2.1,
        Color::new(1.0, 0.72, 0.25, 0.35),
    );
    match shot.kind {
        Acorn => {
            line(at(-2.5, 0.0), at(4.5, 0.0), 8.5, color(143, 84, 38));
            draw_triangle(
                at(8.0, 0.0),
                at(3.0, 4.0),
                at(3.0, -4.0),
                color(143, 84, 38),
            );
            line(at(-5.0, -4.0), at(-5.0, 4.0), 4.0, color(76, 48, 27));
            line(at(-7.0, 0.0), at(-10.0, -2.0), 2.0, color(91, 62, 32));
            line(at(-1.0, -2.0), at(3.0, -2.0), 1.5, color(225, 169, 86));
        }
        Wheat => {
            line(at(-17.0, 0.0), at(10.0, 0.0), 2.0, color(173, 113, 38));
            for i in 0..4 {
                let x = i as f32 * 3.4 - 4.0;
                for sign in [-1.0, 1.0] {
                    line(at(x - 3.0, sign * 4.6), at(x + 2.0, 0.0), 3.4, GOLD);
                }
            }
        }
        BappleCan => {
            let angle = time * 12.0 + p.x * 0.012;
            let u = vec2(angle.cos(), angle.sin());
            let v = vec2(-u.y, u.x);
            let a = p - u * 8.0;
            let b = p + u * 8.0;
            draw_triangle(a + v * 6.0, a - v * 6.0, b + v * 6.0, color(178, 31, 45));
            draw_triangle(b + v * 6.0, b - v * 6.0, a - v * 6.0, color(178, 31, 45));
            line(a - v * 6.0, a + v * 6.0, 3.0, LIGHTGRAY);
            line(b - v * 6.0, b + v * 6.0, 3.0, LIGHTGRAY);
            line(
                p - u * 3.7 + v * 1.5,
                p + u * 3.7 + v * 1.5,
                2.4,
                color(251, 223, 175),
            );
            dot(p - v * 2.8, 2.1, color(237, 180, 59));
        }
        Foam => {
            line(at(-15.0, 0.0), at(0.0, 0.0), 5.0, color(209, 142, 40));
            for (x, y, r) in [
                (-3.0, -3.0, 4.5),
                (2.8, -1.0, 4.0),
                (0.0, 3.0, 4.5),
                (4.0, 3.0, 2.7),
            ] {
                dot(at(x, y), r, color(255, 243, 205));
            }
            dot(at(2.0, -3.0), 1.4, WHITE);
        }
        MascotBall => {
            dot(p, 7.5, color(28, 28, 25));
            dot(p, 5.9, color(199, 153, 32));
            let a = time * 12.0;
            let q = vec2(a.cos(), a.sin());
            let v = vec2(-q.y, q.x);
            line(p - q * 5.0, p + q * 5.0, 2.2, BLACK);
            line(p - v * 4.5, p + v * 4.5, 2.2, BLACK);
        }
        CartWheel => {
            dot(p, 8.0, color(36, 38, 41));
            dot(p, 4.8, color(160, 172, 178));
            let a = time * 16.0;
            let q = vec2(a.cos(), a.sin());
            let v = vec2(-q.y, q.x);
            line(p - q * 4.0, p + q * 4.0, 1.8, DARKGRAY);
            line(p - v * 4.0, p + v * 4.0, 1.8, DARKGRAY);
        }
        PoliceRound => {
            line(
                at(-25.0, 0.0),
                at(-6.0, 0.0),
                2.6,
                Color::new(1.0, 0.62, 0.15, 0.68),
            );
            line(at(-4.0, 0.0), at(3.0, 0.0), 5.0, color(224, 172, 64));
            draw_triangle(
                at(8.0, 0.0),
                at(2.0, -2.5),
                at(2.0, 2.5),
                color(230, 224, 198),
            );
            line(at(-4.0, -1.0), at(2.0, -1.0), 1.2, WHITE);
        }
    }
}

fn draw_campus_police_weapon(enemy: &dyn crate::game::enemy::Enemy, player: Vec2) {
    use crate::game::enemy::EnemyKind;
    if enemy.kind() != EnemyKind::WsuPolice {
        return;
    }
    let p = enemy.position();
    let r = enemy.kind().radius() * 1.25;
    let d = (player - p).try_normalize().unwrap_or(Vec2::X);
    let n = vec2(-d.y, d.x);
    let hand = p + vec2(0.0, -r * 0.25) + d * r * 0.65;
    let muzzle = hand + d * r * 0.8;
    draw_line(hand.x, hand.y, muzzle.x, muzzle.y, r * 0.22, DARKGRAY);
    draw_line(
        hand.x,
        hand.y,
        (hand + n * r * 0.3).x,
        (hand + n * r * 0.3).y,
        r * 0.19,
        BLACK,
    );
    draw_line(
        (hand - n * r * 0.06).x,
        (hand - n * r * 0.06).y,
        (muzzle - n * r * 0.06).x,
        (muzzle - n * r * 0.06).y,
        r * 0.05,
        LIGHTGRAY,
    );
}

fn draw_motion_hostile_projectile(shot: &crate::game::enemy_attacks::HostileShot, time: f32) {
    use crate::game::enemy_attacks::ShotKind::*;
    let p = shot.position;
    let d = shot.heading();
    let n = vec2(-d.y, d.x);
    let at = |x: f32, y: f32| p + d * x + n * y;
    let line = |a: Vec2, b: Vec2, w: f32, c: Color| draw_line(a.x, a.y, b.x, b.y, w, c);
    let dot = |a: Vec2, r: f32, c: Color| draw_circle(a.x, a.y, r, c);
    let color = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    line(
        at(-23.0, 0.0),
        at(-8.0, 0.0),
        2.1,
        Color::new(1.0, 0.72, 0.25, 0.35),
    );
    match shot.kind {
        Acorn => {
            line(at(-2.5, 0.0), at(4.5, 0.0), 8.5, color(143, 84, 38));
            draw_triangle(
                at(8.0, 0.0),
                at(3.0, 4.0),
                at(3.0, -4.0),
                color(143, 84, 38),
            );
            line(at(-5.0, -4.0), at(-5.0, 4.0), 4.0, color(76, 48, 27));
            line(at(-7.0, 0.0), at(-10.0, -2.0), 2.0, color(91, 62, 32));
            line(at(-1.0, -2.0), at(3.0, -2.0), 1.5, color(225, 169, 86));
        }
        Wheat => {
            line(at(-17.0, 0.0), at(10.0, 0.0), 2.0, color(173, 113, 38));
            for i in 0..4 {
                let x = i as f32 * 3.4 - 4.0;
                for sign in [-1.0, 1.0] {
                    line(at(x - 3.0, sign * 4.6), at(x + 2.0, 0.0), 3.4, GOLD);
                }
            }
        }
        BappleCan => {
            let angle = time * 12.0 + p.x * 0.012;
            let u = vec2(angle.cos(), angle.sin());
            let v = vec2(-u.y, u.x);
            let a = p - u * 8.0;
            let b = p + u * 8.0;
            draw_triangle(a + v * 6.0, a - v * 6.0, b + v * 6.0, color(178, 31, 45));
            draw_triangle(b + v * 6.0, b - v * 6.0, a - v * 6.0, color(178, 31, 45));
            line(a - v * 6.0, a + v * 6.0, 3.0, LIGHTGRAY);
            line(b - v * 6.0, b + v * 6.0, 3.0, LIGHTGRAY);
            line(
                p - u * 3.7 + v * 1.5,
                p + u * 3.7 + v * 1.5,
                2.4,
                color(251, 223, 175),
            );
            dot(p - v * 2.8, 2.1, color(237, 180, 59));
        }
        Foam => {
            line(at(-15.0, 0.0), at(0.0, 0.0), 5.0, color(209, 142, 40));
            for (x, y, r) in [
                (-3.0, -3.0, 4.5),
                (2.8, -1.0, 4.0),
                (0.0, 3.0, 4.5),
                (4.0, 3.0, 2.7),
            ] {
                dot(at(x, y), r, color(255, 243, 205));
            }
            dot(at(2.0, -3.0), 1.4, WHITE);
        }
        MascotBall => {
            dot(p, 7.5, color(28, 28, 25));
            dot(p, 5.9, color(199, 153, 32));
            let a = time * 12.0;
            let q = vec2(a.cos(), a.sin());
            let v = vec2(-q.y, q.x);
            line(p - q * 5.0, p + q * 5.0, 2.2, BLACK);
            line(p - v * 4.5, p + v * 4.5, 2.2, BLACK);
        }
        CartWheel => {
            dot(p, 8.0, color(36, 38, 41));
            dot(p, 4.8, color(160, 172, 178));
            let a = time * 16.0;
            let q = vec2(a.cos(), a.sin());
            let v = vec2(-q.y, q.x);
            line(p - q * 4.0, p + q * 4.0, 1.8, DARKGRAY);
            line(p - v * 4.0, p + v * 4.0, 1.8, DARKGRAY);
        }
        PoliceRound => {
            line(
                at(-25.0, 0.0),
                at(-6.0, 0.0),
                2.6,
                Color::new(1.0, 0.62, 0.15, 0.68),
            );
            line(at(-4.0, 0.0), at(3.0, 0.0), 5.0, color(224, 172, 64));
            draw_triangle(
                at(8.0, 0.0),
                at(2.0, -2.5),
                at(2.0, 2.5),
                color(230, 224, 198),
            );
            line(at(-4.0, -1.0), at(2.0, -1.0), 1.2, WHITE);
        }
    }
}
fn draw_enemy_throw_motion(enemy: &dyn crate::game::enemy::Enemy) {
    use crate::game::enemy_attacks::ShotKind;
    let Some((aim, progress, kind)) = enemy.throw_pose() else {
        return;
    };
    let p = enemy.position();
    let r = enemy.kind().radius() * 1.25;
    let d = aim.try_normalize().unwrap_or(Vec2::X);
    let n = vec2(-d.y, d.x);
    let shoulder = p + vec2(0.0, -r * 0.35) + n * r * 0.30;
    let swing = if progress < 1.0 {
        -0.9 + 1.9 * progress
    } else {
        1.0 - 0.55 * (progress - 1.0)
    };
    let hand = shoulder + d * r * swing + n * r * (0.42 - 0.5 * swing);
    let elbow = shoulder + d * r * swing * 0.45 + n * r * 0.52;
    let arm = match kind {
        ShotKind::PoliceRound => Color::from_rgba(34, 53, 82, 255),
        ShotKind::BappleCan => Color::from_rgba(211, 169, 126, 255),
        _ => Color::from_rgba(148, 112, 70, 255),
    };
    draw_line(
        shoulder.x,
        shoulder.y,
        elbow.x,
        elbow.y,
        (r * 0.33).max(2.0),
        arm,
    );
    draw_line(elbow.x, elbow.y, hand.x, hand.y, (r * 0.24).max(2.0), arm);
    if progress < 1.0 {
        match kind {
            ShotKind::PoliceRound => {
                let muzzle = hand + d * r * 0.5;
                draw_line(hand.x, hand.y, muzzle.x, muzzle.y, 4.0, DARKGRAY);
            }
            ShotKind::BappleCan => {
                draw_rectangle(hand.x - 3.5, hand.y - 6.0, 7.0, 12.0, RED);
                draw_line(
                    hand.x - 3.0,
                    hand.y - 6.0,
                    hand.x + 3.0,
                    hand.y - 6.0,
                    2.0,
                    LIGHTGRAY,
                );
            }
            ShotKind::Wheat => {
                let tip = hand + d * 9.0;
                draw_line(hand.x, hand.y, tip.x, tip.y, 2.0, GOLD);
            }
            ShotKind::Acorn => {
                draw_circle(hand.x, hand.y, 4.0, BROWN);
                draw_circle(hand.x, hand.y - 2.0, 3.0, DARKBROWN);
            }
            ShotKind::Foam => {
                draw_circle(hand.x, hand.y, 4.0, WHITE);
            }
            _ => draw_circle(hand.x, hand.y, 3.0, GOLD),
        }
    } else {
        let alpha = (2.0 - progress).clamp(0.0, 1.0);
        let end = hand + d * r * (0.35 + 0.9 * (progress - 1.0));
        draw_line(
            hand.x,
            hand.y,
            end.x,
            end.y,
            2.0,
            Color::new(1.0, 0.84, 0.40, alpha * 0.7),
        );
        for j in 0..3 {
            let q = hand + d * r * (0.3 + j as f32 * 0.25) + n * (j as f32 - 1.0) * 3.0;
            draw_circle(q.x, q.y, 1.8, Color::new(1.0, 0.84, 0.40, alpha));
        }
    }
}

// Animated, mouse-and-keyboard stage selection. All artwork is procedural.
fn menu_rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    let s = (screen_width() / 1000.0)
        .min(screen_height() / 650.0)
        .max(0.01);
    Rect::new(
        (screen_width() - 1000.0 * s) * 0.5 + x * s,
        (screen_height() - 650.0 * s) * 0.5 + y * s,
        w * s,
        h * s,
    )
}
fn menu_card(i: usize) -> Rect {
    menu_rect(40.0 + i as f32 * 310.0, 210.0, 300.0, 245.0)
}
fn menu_start_rect() -> Rect {
    menu_rect(325.0, 483.0, 350.0, 65.0)
}
fn menu_hover(r: Rect) -> bool {
    let (x, y) = mouse_position();
    r.contains(vec2(x, y))
}
pub fn menu_stage_click() -> Option<crate::game::stage::Stage> {
    use crate::game::stage::Stage;
    if !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    [Stage::Fields, Stage::Campus, Stage::Downtown]
        .into_iter()
        .enumerate()
        .find_map(|(i, stage)| menu_hover(menu_card(i)).then_some(stage))
}
pub fn menu_start_clicked() -> bool {
    is_mouse_button_pressed(MouseButton::Left) && menu_hover(menu_start_rect())
}
fn menu_label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let p = menu_rect(x, y, 0.0, 0.0);
    let scale = (screen_width() / 1000.0)
        .min(screen_height() / 650.0)
        .max(0.01);
    let size = (size * scale).max(1.0);
    let m = measure_text(text, None, size.round().clamp(1.0, 65535.0) as u16, 1.0);
    draw_text(text, p.x - m.width * 0.5, p.y, size, color);
}
fn menu_fill(r: Rect, c: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, c);
}
fn menu_preview(r: Rect, i: usize, t: f32) {
    let c = |x: u8, y: u8, z: u8| Color::from_rgba(x, y, z, 255);
    let p = |x: f32, y: f32| vec2(r.x + x * r.w, r.y + y * r.h);
    let box_at = |x: f32, y: f32, w: f32, h: f32, col: Color| {
        let q = p(x, y);
        draw_rectangle(q.x, q.y, w * r.w, h * r.h, col);
    };
    let tri = |a: (f32, f32), b: (f32, f32), d: (f32, f32), col: Color| {
        draw_triangle(p(a.0, a.1), p(b.0, b.1), p(d.0, d.1), col)
    };
    menu_fill(r, c(112, 158, 175));
    let sun = p(0.79, 0.19);
    draw_circle(sun.x, sun.y, r.h * 0.12, c(250, 213, 137));
    for j in 0..3 {
        let x = (0.1 + j as f32 * 0.31 + (t * 0.025).sin() * 0.035).clamp(0.08, 0.92);
        let q = p(x, 0.18 + j as f32 * 0.06);
        draw_ellipse(
            q.x,
            q.y,
            r.w * 0.075,
            r.h * 0.027,
            0.0,
            Color::new(1.0, 1.0, 1.0, 0.45),
        );
    }
    match i {
        0 => {
            tri((0.0, 0.61), (0.28, 0.29), (0.82, 0.85), c(99, 133, 77));
            tri((0.2, 0.84), (0.70, 0.31), (1.0, 0.61), c(116, 149, 84));
            box_at(0.0, 0.63, 1.0, 0.37, c(193, 150, 67));
            box_at(0.34, 0.45, 0.31, 0.31, c(145, 47, 48));
            tri((0.29, 0.46), (0.50, 0.26), (0.70, 0.46), c(64, 48, 43));
            box_at(0.46, 0.58, 0.10, 0.18, c(80, 46, 36));
            box_at(0.37, 0.49, 0.07, 0.08, c(241, 209, 147));
            for j in 0..25 {
                let x = 0.02 + j as f32 * 0.04;
                let a = p(x, 0.98);
                let b = p(x + 0.012 * (t * 2.0 + j as f32).sin(), 0.80);
                draw_line(a.x, a.y, b.x, b.y, (r.w * 0.009).max(1.0), c(245, 205, 104));
            }
        }
        1 => {
            box_at(0.0, 0.69, 1.0, 0.31, c(90, 128, 78));
            box_at(0.0, 0.83, 1.0, 0.17, c(188, 177, 155));
            box_at(0.06, 0.45, 0.49, 0.28, c(155, 65, 53));
            tri((0.03, 0.45), (0.30, 0.30), (0.58, 0.45), c(74, 50, 49));
            box_at(0.65, 0.20, 0.17, 0.55, c(149, 66, 54));
            tri((0.63, 0.20), (0.735, 0.06), (0.84, 0.20), c(65, 50, 48));
            let q = p(0.735, 0.31);
            draw_circle(q.x, q.y, r.h * 0.065, WHITE);
            draw_line(q.x, q.y, q.x, q.y - r.h * 0.04, 2.0, DARKGRAY);
            draw_line(q.x, q.y, q.x + r.w * 0.021, q.y, 2.0, DARKGRAY);
            for j in 0..5 {
                box_at(0.09 + j as f32 * 0.09, 0.51, 0.05, 0.12, c(218, 202, 161));
            }
            let q = p(0.89, 0.76);
            draw_circle(q.x, q.y, r.h * 0.12, c(49, 99, 58));
        }
        _ => {
            box_at(0.0, 0.68, 1.0, 0.32, c(68, 72, 75));
            for j in 0..4 {
                let x = 0.025 + j as f32 * 0.245;
                let y = 0.27 + (j % 2) as f32 * 0.12;
                let colors = [
                    c(148, 76, 56),
                    c(199, 171, 124),
                    c(135, 143, 126),
                    c(162, 86, 59),
                ];
                box_at(x, y, 0.22, 0.68 - y, colors[j]);
                box_at(x + 0.025, y + 0.075, 0.17, 0.09, c(51, 76, 84));
                box_at(x + 0.025, 0.52, 0.17, 0.15, c(44, 69, 72));
                box_at(x, 0.45, 0.22, 0.07, c(226, 203, 165));
            }
            for j in 0..6 {
                box_at(j as f32 * 0.18, 0.85, 0.08, 0.016, c(237, 204, 106));
            }
            let x = ((t * 0.17).fract() * 0.85).clamp(0.02, 0.84);
            box_at(x, 0.74, 0.13, 0.10, c(141, 27, 52));
            box_at(x + 0.04, 0.70, 0.07, 0.05, c(141, 27, 52));
        }
    }
}
fn draw_palouse_menu(world: &WorldMap) {
    use crate::game::stage::Stage;
    let c = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    let t = get_time() as f32;
    let w = screen_width();
    let h = screen_height();
    let scale = (w / 1000.0).min(h / 650.0).max(0.01);
    clear_background(c(24, 37, 39));
    for i in 0..32 {
        let f = i as f32 / 32.0;
        draw_rectangle(
            0.0,
            h * f,
            w,
            h / 32.0 + 1.0,
            Color::new(0.10 + 0.15 * f, 0.20 + 0.08 * f, 0.23 - 0.10 * f, 1.0),
        );
    }
    for layer in 0..3 {
        let l = layer as f32;
        let color = Color::new(0.17 + 0.065 * l, 0.28 + 0.045 * l, 0.23 - 0.035 * l, 1.0);
        for i in 0..60 {
            let x = w * i as f32 / 60.0;
            let next = w * (i + 1) as f32 / 60.0;
            let hill =
                |v: f32| h * (0.65 + 0.09 * l + 0.045 * (v * 0.009 + t * 0.06 + l * 2.3).sin());
            draw_triangle(vec2(x, hill(x)), vec2(next, hill(next)), vec2(x, h), color);
            draw_triangle(vec2(next, hill(next)), vec2(next, h), vec2(x, h), color);
        }
    }
    for i in 0..46 {
        let n = i as f32;
        let x = (n * 131.37 + t * (6.0 + n % 5.0)).rem_euclid(w.max(1.0));
        let y = (n * 71.29 + (t * 0.8 + n).sin() * 12.0).rem_euclid(h.max(1.0));
        draw_circle(
            x,
            y,
            (1.0 + n % 3.0) * scale,
            Color::new(1.0, 0.81, 0.36, 0.20),
        );
    }
    menu_label(
        "WSU  /  PALOUSE SURVIVAL",
        500.0,
        55.0,
        20.0,
        c(245, 203, 117),
    );
    let pulse = (t * 2.0).sin() * 0.5 + 0.5;
    menu_label("PALOUSE PLUNDERS", 502.0, 119.0, 58.0, c(13, 21, 25));
    menu_label("PALOUSE PLUNDERS", 500.0, 116.0, 58.0, c(255, 237, 189));
    let mins = crate::game::enemy::RUN_SECONDS as u32 / 60;
    menu_label(
        &format!("{} MINUTES  |  THREE BOSSES  |  ONE SURVIVOR", mins),
        500.0,
        151.0,
        21.0,
        c(230, 225, 205),
    );
    menu_label(
        "CHOOSE YOUR BATTLEGROUND",
        500.0,
        194.0,
        22.0,
        c(255, 221, 155),
    );
    let titles = ["Palouse Fields", "WSU Campus", "Downtown Pullman"];
    let descriptions = [
        "Wheat fields & wild creatures",
        "Mascots, scooters & campus chaos",
        "Main Street & runaway mayhem",
    ];
    for (i, stage) in [Stage::Fields, Stage::Campus, Stage::Downtown]
        .into_iter()
        .enumerate()
    {
        let r = menu_card(i);
        let selected = world.stage() == stage;
        let hover = menu_hover(r);
        menu_fill(
            Rect::new(r.x + 5.0 * scale, r.y + 7.0 * scale, r.w, r.h),
            Color::new(0.0, 0.0, 0.0, 0.32),
        );
        menu_fill(
            r,
            if selected {
                c(96, 32, 47)
            } else if hover {
                c(54, 72, 69)
            } else {
                c(36, 49, 49)
            },
        );
        let border = if selected {
            Color::new(1.0, 0.68 + 0.14 * pulse, 0.26, 1.0)
        } else if hover {
            c(235, 218, 170)
        } else {
            c(92, 112, 105)
        };
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            (if selected { 4.0 } else { 2.0 }) * scale,
            border,
        );
        let preview = menu_rect(49.0 + i as f32 * 310.0, 219.0, 282.0, 145.0);
        menu_preview(preview, i, t);
        let x = 190.0 + i as f32 * 310.0;
        menu_label(titles[i], x, 394.0, 26.0, WHITE);
        menu_label(descriptions[i], x, 418.0, 15.0, c(229, 223, 204));
        menu_label(
            &format!(
                "{}  /  {}",
                i + 1,
                if selected {
                    "SELECTED"
                } else if hover {
                    "CLICK TO SELECT"
                } else {
                    "SELECT"
                }
            ),
            x,
            443.0,
            16.0,
            border,
        );
    }
    let b = menu_start_rect();
    let hot = menu_hover(b);
    menu_fill(b, if hot { c(199, 53, 74) } else { c(158, 38, 60) });
    draw_rectangle_lines(b.x, b.y, b.w, b.h, 3.0 * scale, c(255, 209, 117));
    menu_label("START SURVIVAL", 500.0, 525.0, 31.0, WHITE);
    menu_label(
        "Click a map or press 1-3  /  Enter to play  /  Esc to quit",
        500.0,
        576.0,
        18.0,
        c(228, 222, 202),
    );
    menu_label(
        "WASD to move  |  Automatic attacks  |  Collect XP to upgrade",
        500.0,
        601.0,
        17.0,
        c(228, 222, 202),
    );
    menu_label(
        "Created by Michael, Yuta, Neto and Travis",
        500.0,
        632.0,
        18.0,
        c(248, 207, 129),
    );
}
