//! Biogenesis viewer: the Java program's window (menus, toolbars, statistics, parameters)
//! around a world that is simulated on its own thread and drawn on the GPU.
mod render;
mod sim_thread;
mod ui;

use biogenesis_core::parallel::default_threads;
use biogenesis_core::sim::Settings;
use macroquad::prelude::*;
use sim_thread::{Cmd, Frame};
use std::time::Instant;

fn window_conf() -> Conf {
    Conf {
        window_title: "Biogenesis".to_owned(),
        window_width: 1280,
        window_height: 800,
        high_dpi: true,
        ..Default::default()
    }
}

/// A new seed every time (from the clock).
pub fn random_seed() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| (d.as_nanos() & 0xFFFF_FFFF_FFFF) as i64)
}

fn parse_args() -> Settings {
    let mut s = Settings { threads: 0, seed: random_seed(), ..Default::default() };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut val = || args.next().and_then(|v| v.parse::<i64>().ok());
        match a.as_str() {
            "--seed" => s.seed = val().unwrap_or(0),
            "--threads" => s.threads = val().unwrap_or(0) as usize,
            "--exact" => s.threads = 1,
            "--width" => s.width = val().unwrap_or(7200) as i32,
            "--height" => s.height = val().unwrap_or(7200) as i32,
            "--organisms" => s.organisms = val().unwrap_or(0) as i32,
            "--no-scale" => s.scale_atmosphere = false,
            _ => {}
        }
    }
    s
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut settings = parse_args();
    let cores = default_threads();
    if settings.threads == 0 {
        settings.threads = cores;
    }
    let mut app = ui::App::new(settings.clone(), cores);
    let sim = sim_thread::start(settings.clone());

    let mut renderer = {
        let InternalGlContext { quad_context: ctx, .. } = unsafe { get_internal_gl() };
        render::WorldRenderer::new(ctx)
    };

    let mut zoom = 0.1f32; // screen pixels per world unit
    let mut middle = [settings.width as f32 / 2.0, settings.height as f32 / 2.0];
    let mut world_size = (settings.width, settings.height);
    let mut fit = true;
    let mut sent_zoom = 0.0f32;
    let mut arrived = Instant::now();
    let mut interval = 1.0f32 / 60.0;
    let mut last_mouse = mouse_position();
    let mut press: Option<(f32, f32)> = None;
    let mut dragging = false;

    loop {
        let (sw, sh) = (screen_width(), screen_height());

        // The newest finished frame, if there is one: upload its geometry.
        let frame: Option<Frame> = sim.latest.lock().unwrap().take();
        if let Some(f) = frame {
            if f.has_geometry {
                let InternalGlContext { quad_context: ctx, .. } = unsafe { get_internal_gl() };
                renderer.upload(ctx, &f.instances);
                arrived = Instant::now();
                interval = f.interval.max(1.0 / 240.0);
            }
            if let Some(text) = &f.copied {
                macroquad::miniquad::window::clipboard_set(text);
            }
            let instances = app.take_frame(f);
            let _ = sim.recycle.send(instances);
        }
        // A world of another size arrived (loaded or new): show all of it.
        let st = &app.stats;
        if st.width > 0 && (st.width, st.height) != world_size {
            world_size = (st.width, st.height);
            fit = true;
        }

        // The world area: between the menu bar and the bottom panels.
        let (top, bottom) = (app.top_height, app.bottom_height);
        let view_h = (sh - top - bottom).max(50.0);
        let view_cy = top + view_h / 2.0;
        if fit || app.fit_requested {
            zoom = (sw / world_size.0 as f32).min(view_h / world_size.1 as f32) * 0.98;
            middle = [world_size.0 as f32 / 2.0, world_size.1 as f32 / 2.0];
            fit = false;
            app.fit_requested = false;
            app.follow = false;
        }
        let to_world = |x: f32, y: f32, zoom: f32, middle: [f32; 2]| {
            [middle[0] + (x - sw / 2.0) / zoom, middle[1] + (y - view_cy) / zoom]
        };

        // Mouse on the world (not on a menu or window).
        let mouse = mouse_position();
        let free = !app.pointer_on_ui;
        if is_mouse_button_pressed(MouseButton::Left) && free {
            press = Some(mouse);
            dragging = false;
            app.context_menu = None;
        }
        if let Some(p) = press {
            if is_mouse_button_down(MouseButton::Left) {
                if dragging || (mouse.0 - p.0).abs() + (mouse.1 - p.1).abs() > 4.0 {
                    dragging = true;
                    app.follow = false;
                    middle[0] -= (mouse.0 - last_mouse.0) / zoom;
                    middle[1] -= (mouse.1 - last_mouse.1) / zoom;
                }
            } else {
                if !dragging {
                    let w = to_world(p.0, p.1, zoom, middle);
                    let _ = sim.tx.send(Cmd::Select(w[0] as i32, w[1] as i32));
                }
                press = None;
            }
        }
        if is_mouse_button_pressed(MouseButton::Right) && free {
            let w = to_world(mouse.0, mouse.1, zoom, middle);
            let _ = sim.tx.send(Cmd::Select(w[0] as i32, w[1] as i32));
            app.context_menu = Some(ui::ContextMenu { screen: mouse, world: (w[0] as i32, w[1] as i32) });
        }
        last_mouse = mouse;
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && free {
            // Zoom around the mouse pointer.
            let before = to_world(mouse.0, mouse.1, zoom, middle);
            zoom = (zoom * if wheel > 0.0 { 1.25 } else { 0.8 }).clamp(0.005, 60.0);
            let after = to_world(mouse.0, mouse.1, zoom, middle);
            middle = [middle[0] + before[0] - after[0], middle[1] + before[1] - after[1]];
        }
        if app.follow {
            if let Some(info) = &app.selected {
                middle = [info.x as f32, info.y as f32];
            }
        }
        if (zoom - sent_zoom).abs() > sent_zoom * 0.05 {
            sent_zoom = zoom;
            let _ = sim.tx.send(Cmd::Zoom(zoom));
        }
        app.mouse_world = {
            let w = to_world(mouse.0, mouse.1, zoom, middle);
            (w[0] as i32, w[1] as i32)
        };
        if !app.keyboard_on_ui {
            app.keys(&sim.tx);
        }

        // Draw.
        clear_background(BLACK);
        let to_screen = |x: f32, y: f32| ((x - middle[0]) * zoom + sw / 2.0, (y - middle[1]) * zoom + view_cy);
        let (bx0, by0) = to_screen(0.0, 0.0);
        let (bx1, by1) = to_screen(world_size.0 as f32, world_size.1 as f32);
        draw_rectangle_lines(bx0, by0, bx1 - bx0, by1 - by0, 2.0, Color::new(0.25, 0.25, 0.3, 1.0));
        if app.render {
            let mut gl = unsafe { get_internal_gl() };
            gl.flush();
            let progress = if app.paused { 1.0 } else { (arrived.elapsed().as_secs_f32() / interval).min(1.0) };
            // The shader works in pixels from the middle of the window: shift the middle of
            // the world area to where the world area is.
            let shift = (view_cy - sh / 2.0) / zoom;
            renderer.draw(gl.quad_context, zoom, [middle[0], middle[1] - shift], [sw, sh], progress);
        } else {
            let t = "Not rendering: the world runs as fast as it can. Check Render or press R to see it.";
            let m = measure_text(t, None, 20, 1.0);
            draw_text(t, (sw - m.width) / 2.0, view_cy, 20.0, GRAY);
        }
        // The selected organism: a frame around it.
        if let Some(info) = &app.selected {
            let (x0, y0) = to_screen(info.x as f32 - info.width as f32 / 2.0, info.y as f32 - info.height as f32 / 2.0);
            let (w, h) = ((info.width as f32 * zoom).max(8.0), (info.height as f32 * zoom).max(8.0));
            let c = if info.alive { YELLOW } else { ORANGE };
            draw_rectangle_lines(x0 - 3.0, y0 - 3.0, w + 6.0, h + 6.0, 2.0, c);
        }

        egui_macroquad::ui(|ctx| app.ui(ctx, &sim.tx));
        egui_macroquad::draw();
        if app.quit {
            break;
        }
        next_frame().await
    }
}
