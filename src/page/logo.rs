use leptos::{ev, html::Canvas, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{CanvasRenderingContext2d, Path2d};

use crate::component::{Footer, Header};

const SVG_BODY_PATH: &str = "M 1657.74,2879.99 c 50.44,-0.41 101.06,-17.7 142.72,-52.66 95.23,-79.91 107.65,-221.89 27.74,-317.12 L 645.66,1100.9 v -257 c 547.1,651.89 1094.2,1303.79 1641.3,1955.69 80.29,95.16 221.89,107.63 317.12,27.74 95.22,-79.88 107.65,-221.89 27.74,-317.12 l -898,-1070.18 898.03,-1070.24 c 79.91,-95.23 67.49,-237.21 -27.74,-317.122 -95.23,-79.909 -237.21,-67.488 -317.12,27.744 L 1439.98,1089.85 594.26,81.97 C 571.77,53.492 514.58,0.39673 420.57,0.055908 296.26,0.056396 195.48,100.83 195.48,225.15 V 2046.4 c 0,0 0,0 0,0 0,124.32 100.78,225.1 225.09,225.1 124.32,0 225.09,-100.78 225.09,-225.1 v -245.13 l 837.68,998.32 c 44.95,53.57 109.54,80.93 174.4,80.4 z";

const SVG_DOT_PATH: &str = "m 420.57,2879.51 c 124.32,0 225.09,-100.78 225.09,-225.09 0,-124.32 -100.77,-225.1 -225.09,-225.1 -124.31,0 -225.09,100.78 -225.09,225.1 0,124.31 100.78,225.09 225.09,225.09 z";

fn cubic_bezier(p0: (f64, f64), p1: (f64, f64), p2: (f64, f64), p3: (f64, f64), t: f64) -> (f64, f64) {
    let t = t.clamp(0.0, 1.0);
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;
    (
        uuu * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + ttt * p3.0,
        uuu * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + ttt * p3.1,
    )
}

fn ease_in_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

fn ease_out_quad(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * (2.0 - t)
}

#[derive(Clone, Copy)]
struct TrailPoint {
    x: f64,
    y: f64,
    r: f64,
    alpha: f64,
}

#[component]
pub fn Logo() -> impl IntoView {
    let canvas_ref = NodeRef::<Canvas>::new();
    let (speed, set_speed) = signal(1.0f64);
    let (replay_trigger, set_replay_trigger) = signal(0usize);

    let raf_id: StoredValue<Option<i32>> = StoredValue::new(None);

    let trigger_replay = move || {
        set_replay_trigger.update(|n| *n += 1);
    };

    Effect::new(move |_| {
        let _ = replay_trigger.get();
        let cur_speed = speed.get();

        let Some(canvas) = canvas_ref.get() else {
            return;
        };

        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
            return;
        };

        let body_path2d = Path2d::new_with_path_string(SVG_BODY_PATH).ok();
        let dot_path2d = Path2d::new_with_path_string(SVG_DOT_PATH).ok();

        let start_time = Rc::new(Cell::new(None::<f64>));
        let trail = Rc::new(RefCell::new(Vec::<TrailPoint>::new()));

        let cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let cb_clone = cb.clone();

        *cb.borrow_mut() = Some(Closure::new(move |timestamp: f64| {
            let t0 = start_time.get().unwrap_or_else(|| {
                start_time.set(Some(timestamp));
                timestamp
            });

            let elapsed_real = (timestamp - t0) * 0.001;
            let anim_t = elapsed_real * cur_speed;

            let rect = canvas.get_bounding_client_rect();
            let dpr = window().device_pixel_ratio().max(1.0);
            let display_w = rect.width().max(300.0);
            let display_h = rect.height().max(300.0);
            let px_w = (display_w * dpr) as u32;
            let px_h = (display_h * dpr) as u32;

            if canvas.width() != px_w || canvas.height() != px_h {
                canvas.set_width(px_w);
                canvas.set_height(px_h);
            }

            ctx.save();
            ctx.scale(dpr, dpr).ok();
            ctx.clear_rect(0.0, 0.0, display_w, display_h);

            // Compute centered logo bounding box
            let logo_size = (display_w.min(display_h) * 0.62).clamp(240.0, 560.0);
            let origin_x = (display_w - logo_size) * 0.5;
            let origin_y = (display_h - logo_size) * 0.5;

            // Normalized coordinate to canvas coordinate:
            let to_canvas = |u: f64, v: f64| (origin_x + u * logo_size, origin_y + v * logo_size);

            // Normalized logo keypoints matching Kkitut_NL.svg:
            let dot_home = (0.1460, 0.0783);
            let stem_top = (0.1460, 0.2895);
            let stem_bot = (0.1460, 0.9218);
            let arm1_tip = (0.7941, 0.0279);
            let arm2_tip = (0.7941, 0.7711);
            let junction = (0.4823, 0.3995);

            let dot_radius = 0.0781 * logo_size;

            // State variables
            let dot_x;
            let dot_y;
            let mut dot_scale = 1.0;
            let mut dot_stretch_x = 1.0;
            let mut dot_stretch_y = 1.0;
            let dot_visible = true;
            let glow_strength;

            // Path draw progress: [stem, arm1, arm2] in 0.0..1.0
            let mut p_stem = 0.0f64;
            let mut p_arm1 = 0.0f64;
            let mut p_arm2 = 0.0f64;

            // Shockwave ring on bounce
            let mut shockwave_r = 0.0f64;
            let mut shockwave_alpha = 0.0f64;

            // -------------------------------------------------------------
            // CONTINUOUS FLUID TRAJECTORY (Zero teleportation, zero stopping)
            // Mirrors continuous movement of purple pen ring in user video.
            // -------------------------------------------------------------

            // 1. Epic Spiral Entry from Top-Right (0.00s .. 1.15s)
            if anim_t < 1.15 {
                let u = (anim_t / 1.15).clamp(0.0, 1.0);
                let ease_u = ease_in_out_cubic(u);

                let p = if ease_u < 0.38 {
                    let sub = ease_u / 0.38;
                    cubic_bezier((1.40, -0.25), (0.85, 0.15), (0.35, 0.40), (0.22, 0.65), sub)
                } else if ease_u < 0.72 {
                    let sub = (ease_u - 0.38) / 0.34;
                    cubic_bezier((0.22, 0.65), (0.15, 0.98), (0.65, 1.05), (0.92, 0.75), sub)
                } else {
                    let sub = (ease_u - 0.72) / 0.28;
                    cubic_bezier((0.92, 0.75), (1.05, 0.35), (0.50, 0.15), stem_top, sub)
                };

                let c = to_canvas(p.0, p.1);
                dot_x = c.0;
                dot_y = c.1;

                dot_scale = 2.6 - 1.6 * ease_out_quad(u);
                glow_strength = 1.3 + 0.6 * (1.0 - u);
            }
            // 2. Tracing Stem straight down (1.15s .. 1.55s)
            else if anim_t < 1.55 {
                let u = ((anim_t - 1.15) / 0.40).clamp(0.0, 1.0);
                let ease_u = ease_in_out_cubic(u);
                p_stem = ease_u;

                let norm_y = stem_top.1 + (stem_bot.1 - stem_top.1) * ease_u;
                let c = to_canvas(stem_top.0, norm_y);
                dot_x = c.0;
                dot_y = c.1;
                dot_stretch_y = 1.15;
                dot_stretch_x = 0.90;
                glow_strength = 1.0;
            }
            // 3. Sweep around bottom curve into Upper Arm tip (1.55s .. 2.05s)
            else if anim_t < 2.05 {
                let u = ((anim_t - 1.55) / 0.50).clamp(0.0, 1.0);
                p_stem = 1.0;
                let ease_u = ease_in_out_cubic(u);
                p_arm1 = ease_u;

                let p = cubic_bezier(stem_bot, (0.35, 0.98), (0.55, 0.40), arm1_tip, ease_u);
                let c = to_canvas(p.0, p.1);
                dot_x = c.0;
                dot_y = c.1;
                dot_stretch_x = 1.12;
                dot_stretch_y = 0.90;
                glow_strength = 1.0;
            }
            // 4. Curl at tip, glide along arm to junction, down-right to Lower Arm tip (2.05s .. 2.50s)
            else if anim_t < 2.50 {
                let u = ((anim_t - 2.05) / 0.45).clamp(0.0, 1.0);
                p_stem = 1.0;
                p_arm1 = 1.0;

                let p = if u < 0.35 {
                    let sub = ease_in_out_cubic(u / 0.35);
                    cubic_bezier(arm1_tip, (0.88, 0.12), (0.65, 0.32), junction, sub)
                } else {
                    let sub = ease_in_out_cubic((u - 0.35) / 0.65);
                    p_arm2 = sub;
                    cubic_bezier(junction, (0.58, 0.52), (0.68, 0.65), arm2_tip, sub)
                };

                let c = to_canvas(p.0, p.1);
                dot_x = c.0;
                dot_y = c.1;
                dot_stretch_y = 1.10;
                dot_stretch_x = 0.92;
                glow_strength = 1.0;
            }
            // 5. Left Whip Arc & Soar high over top (2.50s .. 3.00s)
            else if anim_t < 3.00 {
                p_stem = 1.0;
                p_arm1 = 1.0;
                p_arm2 = 1.0;

                let u = ((anim_t - 2.50) / 0.50).clamp(0.0, 1.0);
                let ease_u = ease_in_out_cubic(u);

                let p = cubic_bezier(
                    arm2_tip,
                    (-0.45, 0.90),
                    (-0.40, -0.22),
                    (0.1460, -0.18),
                    ease_u,
                );
                let c = to_canvas(p.0, p.1);
                dot_x = c.0;
                dot_y = c.1;
                dot_scale = 1.0 + 0.15 * (u * (1.0 - u) * 4.0);
                glow_strength = 1.25;
            }
            // 6. Vertical Gravity Plunge straight down to Dot (3.00s .. 3.22s)
            else if anim_t < 3.22 {
                p_stem = 1.0;
                p_arm1 = 1.0;
                p_arm2 = 1.0;

                let u = ((anim_t - 3.00) / 0.22).clamp(0.0, 1.0);
                let norm_y = -0.18 + (dot_home.1 - (-0.18)) * (u * u);
                let c = to_canvas(dot_home.0, norm_y);
                dot_x = c.0;
                dot_y = c.1;
                dot_stretch_y = 1.0 + 0.35 * u;
                dot_stretch_x = 1.0 - 0.22 * u;
                glow_strength = 1.35;
            }
            // 7. Impact & Damped Spring Bounce into place (3.22s+)
            else {
                p_stem = 1.0;
                p_arm1 = 1.0;
                p_arm2 = 1.0;

                let dt = anim_t - 3.22;
                let target_c = to_canvas(dot_home.0, dot_home.1);
                dot_x = target_c.0;

                if dt < 0.42 {
                    let decay = (-14.0 * dt).exp();
                    let osc = (26.0 * dt).cos();
                    let y_offset = -0.065 * decay * osc * logo_size;
                    dot_y = target_c.1 + y_offset;

                    dot_stretch_y = 1.0 - 0.45 * decay * osc;
                    dot_stretch_x = 1.0 + 0.45 * decay * osc;
                    glow_strength = 1.0 + 1.4 * decay;
                } else {
                    dot_y = target_c.1;
                    dot_stretch_x = 1.0;
                    dot_stretch_y = 1.0;
                    glow_strength = 1.0;
                }

                if dt < 0.55 {
                    shockwave_r = dt * logo_size * 0.55;
                    shockwave_alpha = (1.0 - dt / 0.55).powi(2) * 0.85;
                }
            }

            // -------------------------------------------------------------
            // DRAWING SECTION
            // -------------------------------------------------------------

            // Update trail buffer
            if anim_t < 3.22 {
                let mut tr = trail.borrow_mut();
                tr.push(TrailPoint {
                    x: dot_x,
                    y: dot_y,
                    r: dot_radius * dot_scale * 0.48,
                    alpha: 0.65,
                });
                if tr.len() > 28 {
                    tr.remove(0);
                }
            }

            // Draw trailing particles / glow trail
            {
                let mut tr = trail.borrow_mut();
                let len = tr.len();
                for (idx, p) in tr.iter_mut().enumerate() {
                    let progress = idx as f64 / len.max(1) as f64;
                    let cur_alpha = p.alpha * progress * 0.55;
                    if cur_alpha > 0.01 {
                        ctx.save();
                        ctx.begin_path();
                        let _ = ctx.arc(p.x, p.y, p.r * (0.4 + 0.6 * progress), 0.0, std::f64::consts::TAU);
                        ctx.set_fill_style_str(&format!("rgba(180, 220, 255, {cur_alpha:.3})"));
                        ctx.fill();
                        ctx.restore();
                    }
                }
            }

            // 1. Draw Logo Body (Clipped strictly to official SVG path, or solid fill when finished)
            if let Some(body_path) = &body_path2d {
                ctx.save();
                ctx.translate(origin_x, origin_y).ok();
                let s = logo_size / 3840.0;
                ctx.scale(s * (4.0 / 3.0), -s * (4.0 / 3.0)).ok();
                ctx.translate(0.0, -2880.0).ok();

                if anim_t >= 2.50 {
                    // Logo fully drawn: solid fill official vector path
                    ctx.set_fill_style_str("#ffffff");
                    ctx.fill_with_path_2d(body_path);
                } else if anim_t >= 1.15 {
                    // Clip strictly to official body path - prevents any crack, slit, or leak!
                    ctx.clip_with_path_2d(body_path);

                    ctx.set_stroke_style_str("#ffffff");
                    ctx.set_line_width(680.0);
                    ctx.set_line_cap("round");
                    ctx.set_line_join("round");

                    // Stem: X = 420.57, Y from 2046.4 down to 225.15
                    if p_stem > 0.0 {
                        ctx.begin_path();
                        ctx.move_to(420.57, 2046.4);
                        let cur_y = 2046.4 + (225.15 - 2046.4) * p_stem;
                        ctx.line_to(420.57, cur_y);
                        ctx.stroke();
                    }

                    // Upper arm: X from 420.57 to 2286.96, Y from 600.0 to 2799.59
                    if p_arm1 > 0.0 {
                        ctx.begin_path();
                        ctx.move_to(420.57, 600.0);
                        let cur_x = 420.57 + (2286.96 - 420.57) * p_arm1;
                        let cur_y = 600.0 + (2799.59 - 600.0) * p_arm1;
                        ctx.line_to(cur_x, cur_y);
                        ctx.stroke();
                    }

                    // Lower arm: X from 1388.96 to 2286.99, Y from 1729.41 to 659.17
                    if p_arm2 > 0.0 {
                        ctx.begin_path();
                        ctx.move_to(1388.96, 1729.41);
                        let cur_x = 1388.96 + (2286.99 - 1388.96) * p_arm2;
                        let cur_y = 1729.41 + (659.17 - 1729.41) * p_arm2;
                        ctx.line_to(cur_x, cur_y);
                        ctx.stroke();
                    }
                }
                ctx.restore();
            }

            // 2. Shockwave ring after dot impact
            if shockwave_alpha > 0.01 {
                let home_c = to_canvas(dot_home.0, dot_home.1);
                ctx.save();
                ctx.begin_path();
                let _ = ctx.arc(home_c.0, home_c.1, shockwave_r, 0.0, std::f64::consts::TAU);
                ctx.set_line_width(3.0 * (1.0 - shockwave_alpha));
                ctx.set_stroke_style_str(&format!("rgba(255, 255, 255, {shockwave_alpha:.3})"));
                ctx.stroke();
                ctx.restore();
            }

            // 3. Draw The Dot (Glowing orb with squash & stretch)
            if dot_visible {
                let r = dot_radius * dot_scale;
                ctx.save();
                ctx.translate(dot_x, dot_y).ok();
                ctx.scale(dot_stretch_x, dot_stretch_y).ok();

                // Multi-layered soft luminous bloom
                let g_mult = glow_strength.max(0.5);
                ctx.begin_path();
                let _ = ctx.arc(0.0, 0.0, r * 2.8 * g_mult, 0.0, std::f64::consts::TAU);
                ctx.set_fill_style_str("rgba(90, 160, 255, 0.12)");
                ctx.fill();

                ctx.begin_path();
                let _ = ctx.arc(0.0, 0.0, r * 1.8 * g_mult, 0.0, std::f64::consts::TAU);
                ctx.set_fill_style_str("rgba(160, 215, 255, 0.28)");
                ctx.fill();

                ctx.begin_path();
                let _ = ctx.arc(0.0, 0.0, r * 1.25 * g_mult, 0.0, std::f64::consts::TAU);
                ctx.set_fill_style_str("rgba(220, 240, 255, 0.55)");
                ctx.fill();

                // Core solid white sphere
                ctx.begin_path();
                let _ = ctx.arc(0.0, 0.0, r, 0.0, std::f64::consts::TAU);
                ctx.set_fill_style_str("#ffffff");
                ctx.fill();

                ctx.restore();
            }

            // Once settled (anim_t >= 3.50), also overlay the official SVG dot path
            // to ensure 100% exact alignment with official graphic:
            if anim_t >= 3.50 {
                if let Some(dot_path) = &dot_path2d {
                    ctx.save();
                    ctx.translate(origin_x, origin_y).ok();
                    let s = logo_size / 3840.0;
                    ctx.scale(s * (4.0 / 3.0), -s * (4.0 / 3.0)).ok();
                    ctx.translate(0.0, -2880.0).ok();
                    ctx.set_fill_style_str("#ffffff");
                    ctx.fill_with_path_2d(dot_path);
                    ctx.restore();
                }

                // Subtle light sheen sweep across the finished logo (3.50s .. 4.15s)
                if anim_t < 4.20 {
                    let sheen_progress = ((anim_t - 3.50) / 0.65).clamp(0.0, 1.0);
                    let sheen_x = origin_x + (sheen_progress * 1.3 - 0.15) * logo_size;
                    let sheen_alpha = (1.0 - (sheen_progress - 0.5).abs() * 2.0).clamp(0.0, 1.0) * 0.25;

                    ctx.save();
                    ctx.set_fill_style_str(&format!("rgba(255, 255, 255, {sheen_alpha:.3})"));
                    ctx.fill_rect(sheen_x, origin_y, 28.0, logo_size);
                    ctx.restore();
                }
            }

            ctx.restore();

            // Request next frame
            if let Some(f) = cb_clone.borrow().as_ref() {
                if let Ok(id) = window().request_animation_frame(f.as_ref().unchecked_ref()) {
                    raf_id.set_value(Some(id));
                }
            }
        }));

        if let Some(f) = cb.borrow().as_ref() {
            if let Ok(id) = window().request_animation_frame(f.as_ref().unchecked_ref()) {
                raf_id.set_value(Some(id));
            }
        }
    });

    // Space key to replay
    let keydown_h = window_event_listener(ev::keydown, move |ev: leptos::web_sys::KeyboardEvent| {
        if ev.code() == "Space" {
            ev.prevent_default();
            trigger_replay();
        }
    });

    on_cleanup(move || {
        keydown_h.remove();
        if let Some(id) = raf_id.get_value() {
            let _ = window().cancel_animation_frame(id);
        }
    });

    view! {
        <>
            <link rel="stylesheet" href="/style/common.css"/>
            <link rel="stylesheet" href="/style/header.css"/>
            <link rel="stylesheet" href="/style/footer.css"/>
            <link rel="stylesheet" href="/style/page/logo.css"/>

            <div id="app" class="logo-app">
                <Header/>

                <main class="logo-main">
                    <div
                        class="logo-canvas-wrap"
                        on:click=move |_| trigger_replay()
                        title="화면을 클릭하면 애니메이션이 다시 재생됩니다"
                    >
                        <canvas
                            node_ref=canvas_ref
                            class="logo-canvas"
                        />
                    </div>

                    <div class="logo-controls">
                        <button
                            class="logo-replay-btn"
                            on:click=move |e| {
                                e.stop_propagation();
                                trigger_replay();
                            }
                        >
                            <span>"↺"</span>
                            <span>"다시 재생"</span>
                        </button>

                        <div class="logo-speed-group">
                            <button
                                class="logo-speed-btn"
                                class:active=move || (speed.get() - 0.5).abs() < 0.05
                                on:click=move |e| {
                                    e.stop_propagation();
                                    set_speed.set(0.5);
                                    trigger_replay();
                                }
                            >
                                "0.5x"
                            </button>
                            <button
                                class="logo-speed-btn"
                                class:active=move || (speed.get() - 1.0).abs() < 0.05
                                on:click=move |e| {
                                    e.stop_propagation();
                                    set_speed.set(1.0);
                                    trigger_replay();
                                }
                            >
                                "1.0x"
                            </button>
                            <button
                                class="logo-speed-btn"
                                class:active=move || (speed.get() - 1.5).abs() < 0.05
                                on:click=move |e| {
                                    e.stop_propagation();
                                    set_speed.set(1.5);
                                    trigger_replay();
                                }
                            >
                                "1.5x"
                            </button>
                        </div>

                        <span class="logo-hint">"(화면 클릭 / Space)"</span>
                    </div>
                </main>

                <Footer/>
            </div>
        </>
    }
}
