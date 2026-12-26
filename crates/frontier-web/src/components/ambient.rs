use leptos::html;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

#[allow(dead_code)]
pub fn compute_canvas_backing_size(width: f64, height: f64, dpr: f64) -> (u32, u32, f64) {
    let w = if width.is_finite() {
        width.max(1.0)
    } else {
        1280.0
    };
    let h = if height.is_finite() {
        height.max(1.0)
    } else {
        720.0
    };
    let clamped_dpr = if dpr.is_finite() {
        dpr.clamp(1.0, 3.0)
    } else {
        1.0
    };
    let target_w = (w * clamped_dpr).round().max(1.0) as u32;
    let target_h = (h * clamped_dpr).round().max(1.0) as u32;
    (target_w, target_h, clamped_dpr)
}

#[cfg(target_arch = "wasm32")]
mod fx_runtime {
    use leptos::html;
    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    struct Particle {
        x: f64,
        y: f64,
        size: f64,
        color: &'static str,
        glow: &'static str,
        vx: f64,
        vy: f64,
        base_alpha: f64,
        phase: f64,
    }

    struct Spark {
        x: f64,
        y: f64,
        vx: f64,
        vy: f64,
        size: f64,
        color: &'static str,
        age: f64,
        life: f64,
    }

    pub fn prefers_reduced_motion() -> bool {
        web_sys::window()
            .and_then(|w| {
                w.match_media("(prefers-reduced-motion: reduce)")
                    .ok()
                    .flatten()
            })
            .is_some_and(|m| m.matches())
    }

    pub fn fine_pointer() -> bool {
        web_sys::window()
            .and_then(|w| w.match_media("(pointer: fine)").ok().flatten())
            .is_some_and(|m| m.matches())
    }

    fn sync_canvas_dpr(
        canvas: &web_sys::HtmlCanvasElement,
        ctx: &web_sys::CanvasRenderingContext2d,
    ) -> (f64, f64) {
        let Some(win) = web_sys::window() else {
            return (1280.0, 720.0);
        };
        let w = win
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0)
            .max(1.0);
        let h = win
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(720.0)
            .max(1.0);
        let raw_dpr = win.device_pixel_ratio();
        let (target_w, target_h, dpr) = super::compute_canvas_backing_size(w, h, raw_dpr);
        if canvas.width() != target_w || canvas.height() != target_h {
            canvas.set_width(target_w);
            canvas.set_height(target_h);
        }
        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        ctx.set_image_smoothing_enabled(false);
        (w, h)
    }

    pub fn start_atmosphere_loop(canvas_ref: NodeRef<html::Canvas>) {
        let Some(canvas) = canvas_ref.get_untracked() else {
            return;
        };
        let Some(ctx) = canvas
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())
        else {
            return;
        };

        let (width, height) = sync_canvas_dpr(&canvas, &ctx);
        let canvas_store = StoredValue::new_local(canvas);
        let ctx_store = StoredValue::new_local(ctx);

        let _resize_handle = window_event_listener(leptos::ev::resize, move |_| {
            canvas_store.try_with_value(|canvas_el| {
                ctx_store.try_with_value(|c| {
                    let _ = sync_canvas_dpr(canvas_el, c);
                });
            });
        });

        if prefers_reduced_motion() {
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };

        let palette: [(&'static str, &'static str); 6] = [
            ("#ff8000", "rgba(255,128,0,0.8)"),
            ("#ff4400", "rgba(255,68,0,0.8)"),
            ("#ffaa33", "rgba(255,170,51,0.7)"),
            ("#80ff00", "rgba(128,255,0,0.8)"),
            ("#00d2be", "rgba(0,210,190,0.8)"),
            ("#a855f7", "rgba(168,85,247,0.7)"),
        ];

        let particles = StoredValue::new_local(
            (0..48)
                .map(|i| {
                    let (color, glow) = palette[i % palette.len()];
                    Particle {
                        x: js_sys::Math::random() * width,
                        y: js_sys::Math::random() * height,
                        size: if js_sys::Math::random() < 0.5 {
                            3.0
                        } else {
                            2.0
                        },
                        color,
                        glow,
                        vx: (js_sys::Math::random() - 0.5) * 0.35,
                        vy: -0.25 - js_sys::Math::random() * 0.65,
                        base_alpha: 0.25 + js_sys::Math::random() * 0.55,
                        phase: js_sys::Math::random() * std::f64::consts::TAU,
                    }
                })
                .collect::<Vec<_>>(),
        );
        let anim_id = StoredValue::new_local(None::<i32>);
        let timeout_id = StoredValue::new_local(None::<i32>);
        let stopped = StoredValue::new_local(false);
        let time = StoredValue::new_local(0.0_f64);
        let raf_cb = StoredValue::new_local(None::<Closure<dyn FnMut()>>);
        let timer_cb = StoredValue::new_local(None::<Closure<dyn FnMut()>>);

        timer_cb.set_value(Some(Closure::new(move || {
            let _ = timeout_id.try_set_value(None);
            if stopped.try_get_value().unwrap_or(true) {
                return;
            }
            let Some(win) = web_sys::window() else {
                return;
            };
            raf_cb.try_with_value(|slot| {
                if let Some(cb) = slot.as_ref()
                    && let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref())
                {
                    let _ = anim_id.try_set_value(Some(id));
                }
            });
        })));

        raf_cb.set_value(Some(Closure::new(move || {
            let _ = anim_id.try_set_value(None);
            if stopped.try_get_value().unwrap_or(true) {
                return;
            }
            let Some(win) = web_sys::window() else {
                return;
            };
            let t = time.try_get_value().unwrap_or(0.0) + 0.06;
            let _ = time.try_set_value(t);

            let (w, h) = canvas_store
                .try_with_value(|canvas_el| {
                    ctx_store.try_with_value(|c| sync_canvas_dpr(canvas_el, c))
                })
                .flatten()
                .unwrap_or((1280.0, 720.0));

            ctx_store.try_with_value(|c| {
                c.clear_rect(0.0, 0.0, w, h);
                particles.try_update_value(|list| {
                    for p in list.iter_mut() {
                        p.y += p.vy * 2.0;
                        p.x += p.vx * 2.0 + (t + p.phase).sin() * 0.4;
                        if p.y < -10.0 {
                            p.y = h + 10.0;
                            p.x = js_sys::Math::random() * w;
                        }
                        if p.x < -10.0 {
                            p.x = w + 10.0;
                        }
                        if p.x > w + 10.0 {
                            p.x = -10.0;
                        }
                        let alpha =
                            (p.base_alpha + (t * 2.0 + p.phase).sin() * 0.25).clamp(0.1, 0.95);
                        let px = p.x.round();
                        let py = p.y.round();
                        c.save();
                        c.set_fill_style_str(p.glow);
                        c.set_global_alpha(alpha * 0.35);
                        c.fill_rect(px - 1.0, py - 1.0, p.size + 2.0, p.size + 2.0);
                        c.set_fill_style_str(p.color);
                        c.set_global_alpha(alpha);
                        c.fill_rect(px, py, p.size, p.size);
                        c.restore();
                    }
                });
            });

            timer_cb.try_with_value(|slot| {
                if let Some(cb) = slot.as_ref()
                    && let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                        cb.as_ref().unchecked_ref(),
                        66,
                    )
                {
                    let _ = timeout_id.try_set_value(Some(tid));
                }
            });
        })));

        raf_cb.with_value(|slot| {
            if let Some(cb) = slot.as_ref()
                && let Ok(id) = window.request_animation_frame(cb.as_ref().unchecked_ref())
            {
                anim_id.set_value(Some(id));
            }
        });

        on_cleanup(move || {
            let _ = stopped.try_set_value(true);
            if let Some(win) = web_sys::window() {
                if let Some(Some(id)) = anim_id.try_update_value(|v| v.take()) {
                    let _ = win.cancel_animation_frame(id);
                }
                if let Some(Some(tid)) = timeout_id.try_update_value(|v| v.take()) {
                    win.clear_timeout_with_handle(tid);
                }
            }
            let _ = raf_cb.try_update_value(|v| v.take());
            let _ = timer_cb.try_update_value(|v| v.take());
        });
    }

    pub fn attach_cursor_fx(canvas_ref: NodeRef<html::Canvas>) {
        let Some(canvas) = canvas_ref.get_untracked() else {
            return;
        };
        let Some(ctx) = canvas
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())
        else {
            return;
        };

        let _ = sync_canvas_dpr(&canvas, &ctx);
        let canvas_store = StoredValue::new_local(canvas);
        let ctx_store = StoredValue::new_local(ctx);

        let _resize_handle = window_event_listener(leptos::ev::resize, move |_| {
            canvas_store.try_with_value(|c| {
                ctx_store.try_with_value(|ctx| {
                    let _ = sync_canvas_dpr(c, ctx);
                });
            });
        });

        if !fine_pointer() || prefers_reduced_motion() {
            return;
        }

        let sparks = StoredValue::new_local(Vec::<Spark>::new());
        let raf_id = StoredValue::new_local(None::<i32>);
        let raf_cb = StoredValue::new_local(None::<Closure<dyn FnMut()>>);
        let last_pos = StoredValue::new_local((-1000.0_f64, -1000.0_f64));

        raf_cb.set_value(Some(Closure::new(move || {
            let _ = raf_id.try_set_value(None);
            let Some(win) = web_sys::window() else {
                return;
            };
            let (w, h) = canvas_store
                .try_with_value(|c| ctx_store.try_with_value(|ctx| sync_canvas_dpr(c, ctx)))
                .flatten()
                .unwrap_or((0.0, 0.0));
            let mut has_remaining = false;
            ctx_store.try_with_value(|c| {
                c.clear_rect(0.0, 0.0, w, h);
                sparks.try_update_value(|list| {
                    list.retain_mut(|s| {
                        s.age += 16.667;
                        if s.age >= s.life {
                            return false;
                        }
                        s.x += s.vx;
                        s.y += s.vy;
                        s.vy += 0.04;
                        let alpha = (1.0 - s.age / s.life).max(0.0);
                        c.save();
                        c.set_global_alpha(alpha);
                        c.set_fill_style_str(s.color);
                        c.fill_rect(s.x.round(), s.y.round(), s.size, s.size);
                        c.restore();
                        true
                    });
                    has_remaining = !list.is_empty();
                });
            });
            if has_remaining {
                raf_cb.try_with_value(|slot| {
                    if let Some(cb) = slot.as_ref()
                        && let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref())
                    {
                        let _ = raf_id.try_set_value(Some(id));
                    }
                });
            }
        })));

        let _move_handle = window_event_listener(leptos::ev::pointermove, move |e| {
            if e.pointer_type() != "mouse" || prefers_reduced_motion() {
                return;
            }
            if web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.pointer_lock_element())
                .is_some()
            {
                return;
            }
            let (lx, ly) = last_pos.try_get_value().unwrap_or((-1000.0, -1000.0));
            let (cx, cy) = (e.client_x() as f64, e.client_y() as f64);
            let dist = ((cx - lx).powi(2) + (cy - ly).powi(2)).sqrt();
            if dist < 14.0 {
                return;
            }
            let _ = last_pos.try_set_value((cx, cy));
            sparks.try_update_value(|list| {
                if list.len() >= 48 {
                    list.remove(0);
                }
                list.push(Spark {
                    x: cx + 4.0,
                    y: cy + 6.0,
                    vx: (js_sys::Math::random() - 0.5) * 0.9,
                    vy: -0.25 + (js_sys::Math::random() - 0.5) * 0.5,
                    size: 2.0,
                    color: if js_sys::Math::random() < 0.5 {
                        "#22d3ee"
                    } else {
                        "#e8ebed"
                    },
                    age: 0.0,
                    life: 240.0,
                });
            });
            if matches!(raf_id.try_get_value(), Some(None))
                && let Some(win) = web_sys::window()
            {
                raf_cb.try_with_value(|slot| {
                    if let Some(cb) = slot.as_ref()
                        && let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref())
                    {
                        let _ = raf_id.try_set_value(Some(id));
                    }
                });
            }
        });

        on_cleanup(move || {
            if let Some(Some(id)) = raf_id.try_update_value(|v| v.take())
                && let Some(win) = web_sys::window()
            {
                let _ = win.cancel_animation_frame(id);
            }
            let _ = raf_cb.try_update_value(|v| v.take());
        });
    }
}

fn is_3d_pathname(path: &str) -> bool {
    matches!(path, "/world" | "/avatar")
}

#[component]
pub fn MinecraftAtmosphere() -> impl IntoView {
    let location = use_location();
    let canvas_ref = NodeRef::<html::Canvas>::new();
    let is_3d_route = Memo::new(move |_| is_3d_pathname(location.pathname.get().as_str()));

    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        if !is_3d_route.get() && canvas_ref.get().is_some() {
            fx_runtime::start_atmosphere_loop(canvas_ref);
        }
    });

    view! {
        <div
            data-ambient="minecraft-atmosphere"
            aria-hidden="true"
            class=move || {
                if is_3d_route.get() {
                    "hidden"
                } else {
                    "fixed inset-0 pointer-events-none z-0 overflow-hidden select-none print:hidden"
                }
            }
        >
            <div
                class="absolute inset-0 opacity-70"
                style="background-image: radial-gradient(ellipse 70% 45% at 50% 12%, rgba(255, 128, 0, 0.16) 0%, transparent 70%), radial-gradient(ellipse 55% 40% at 85% 28%, rgba(0, 210, 190, 0.12) 0%, transparent 65%), radial-gradient(ellipse 50% 35% at 15% 55%, rgba(16, 185, 129, 0.09) 0%, transparent 60%), radial-gradient(circle 600px at 50% 90%, rgba(234, 111, 0, 0.10) 0%, transparent 70%);"
            ></div>
            <div
                class="absolute inset-0 opacity-40"
                style="background-size: 64px 64px; background-image: linear-gradient(to right, rgba(255, 255, 255, 0.04) 1px, transparent 1px), linear-gradient(to bottom, rgba(255, 255, 255, 0.04) 1px, transparent 1px);"
            ></div>
            <div
                class="absolute inset-0 opacity-25"
                style="background-size: 16px 16px; background-image: linear-gradient(to right, rgba(255, 128, 0, 0.025) 1px, transparent 1px), linear-gradient(to bottom, rgba(0, 210, 190, 0.025) 1px, transparent 1px);"
            ></div>
            <Show when=move || !is_3d_route.get()>
                <canvas node_ref=canvas_ref class="absolute inset-0 w-full h-full block"></canvas>
            </Show>
            <div
                class="absolute inset-0 pointer-events-none"
                style="background: radial-gradient(circle at center, transparent 40%, rgba(5, 5, 8, 0.6) 80%, rgba(5, 5, 8, 0.95) 100%);"
            ></div>
        </div>
    }
}

#[component]
pub fn CursorTelemetryFX() -> impl IntoView {
    let location = use_location();
    let canvas_ref = NodeRef::<html::Canvas>::new();
    let is_3d_route = Memo::new(move |_| is_3d_pathname(location.pathname.get().as_str()));

    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        if !is_3d_route.get() && canvas_ref.get().is_some() {
            fx_runtime::attach_cursor_fx(canvas_ref);
        }
    });

    view! {
        <div
            data-ambient="cursor-telemetry-fx"
            aria-hidden="true"
            class=move || {
                if is_3d_route.get() {
                    "hidden"
                } else {
                    "fixed inset-0 pointer-events-none z-[200] select-none print:hidden"
                }
            }
        >
            <Show when=move || !is_3d_route.get()>
                <canvas node_ref=canvas_ref class="w-full h-full block"></canvas>
            </Show>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::compute_canvas_backing_size;

    #[test]
    fn canvas_backing_size_scales_and_clamps_dpr_across_phone_and_desktop() {
        assert_eq!(
            compute_canvas_backing_size(320.0, 568.0, 2.0),
            (640, 1136, 2.0)
        );
        assert_eq!(
            compute_canvas_backing_size(390.0, 844.0, 3.0),
            (1170, 2532, 3.0)
        );
        assert_eq!(
            compute_canvas_backing_size(1280.0, 720.0, 4.5),
            (3840, 2160, 3.0)
        );
        assert_eq!(
            compute_canvas_backing_size(844.0, 390.0, 0.5),
            (844, 390, 1.0)
        );
        assert_eq!(
            compute_canvas_backing_size(0.0, -10.0, f64::NAN),
            (1, 1, 1.0)
        );
    }
}
