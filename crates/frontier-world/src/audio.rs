use bevy::prelude::*;
use frontier_core::audio_targets::driving_sound_targets;

pub fn generate_pink_noise_samples(sample_rate: u32, duration_secs: f32) -> Vec<f32> {
    let count = ((sample_rate as f32) * duration_secs).max(1.0) as usize;
    let mut out = Vec::with_capacity(count);
    let mut seed: u32 = 0x1337_CAFE;
    let (mut b0, mut b1, mut b2) = (0.0f64, 0.0f64, 0.0f64);
    for _ in 0..count {
        // Deterministic LCG matching pink-noise filter coefficients from lib/audio.ts
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = ((seed as f64) / (u32::MAX as f64)) * 2.0 - 1.0;
        b0 = 0.998_86 * b0 + white * 0.055_517_9;
        b1 = 0.993_32 * b1 + white * 0.075_075_9;
        b2 = 0.969_00 * b2 + white * 0.153_852_0;
        out.push(((b0 + b1 + b2) * 0.12) as f32);
    }
    out
}

#[derive(Resource, Debug, Clone)]
pub struct AudioTargetState {
    pub muted: bool,
    pub volume: f32,
    pub wind_gain: f64,
    pub ambient_engine_gain: f64,
    pub server_hum_gain: f64,
    pub drive_frequency: f64,
    pub drive_cutoff: f64,
    pub drive_gain: f64,
    pub driving_active: bool,
}

impl Default for AudioTargetState {
    fn default() -> Self {
        Self::new(true)
    }
}

impl AudioTargetState {
    pub fn new(muted: bool) -> Self {
        Self {
            muted,
            volume: 0.45,
            wind_gain: 0.18,
            ambient_engine_gain: 0.08,
            server_hum_gain: 0.04,
            drive_frequency: 65.0,
            drive_cutoff: 300.0,
            drive_gain: 0.0,
            driving_active: false,
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn set_volume(&mut self, volume: f32) {
        if volume.is_finite() {
            self.volume = volume.clamp(0.0, 1.0);
        }
    }

    pub fn update_spatial(&mut self, player_x: f64, player_z: f64) {
        let dist_to_track = (player_x - (-15.0)).abs();
        self.ambient_engine_gain = (0.22 - dist_to_track * 0.008).clamp(0.02, 0.22);
        let dist_to_server = (player_x - 10.0).hypot(player_z - 16.0);
        self.server_hum_gain = (0.12 - dist_to_server * 0.006).clamp(0.01, 0.12);
    }

    pub fn update_driving(&mut self, speed_ratio: f64, throttle: f64) {
        let targets = driving_sound_targets(speed_ratio, throttle);
        self.driving_active = true;
        self.drive_frequency = targets.frequency;
        self.drive_cutoff = targets.cutoff;
        self.drive_gain = targets.gain;
    }

    pub fn stop_driving(&mut self) {
        self.driving_active = false;
        self.drive_gain = 0.0;
    }

    pub fn effective_engine_gain(&self) -> f64 {
        if self.muted || !self.driving_active {
            0.0
        } else {
            self.drive_gain
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub mod web_audio {
    use super::*;
    use web_sys::{
        AudioContext, AudioContextState, BiquadFilterType, GainNode, OscillatorNode, OscillatorType,
    };

    const PREF_KEY: &str = "asish_world_audio_enabled";

    struct Nodes {
        ctx: AudioContext,
        master: GainNode,
        ambient_engine_gain: GainNode,
        server_gain: GainNode,
        drive_osc1: Option<OscillatorNode>,
        drive_osc2: Option<OscillatorNode>,
        drive_filter: Option<web_sys::BiquadFilterNode>,
        drive_gain: Option<GainNode>,
    }

    std::thread_local! {
        static AUDIO_NODES: std::cell::RefCell<Option<Nodes>> = const { std::cell::RefCell::new(None) };
    }

    pub fn read_initial_muted_pref() -> bool {
        let Some(window) = web_sys::window() else {
            return true;
        };
        let Ok(Some(storage)) = window.local_storage() else {
            return true;
        };
        match storage.get_item(PREF_KEY) {
            Ok(Some(v)) => v != "true",
            _ => true,
        }
    }

    pub fn write_muted_pref(muted: bool) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Ok(Some(storage)) = window.local_storage() else {
            return;
        };
        let _ = storage.set_item(PREF_KEY, if muted { "false" } else { "true" });
    }

    fn ensure_initialized(volume: f32, muted: bool) {
        AUDIO_NODES.with(|slot| {
            if slot.borrow().is_some() || muted {
                return;
            }
            let Ok(ctx) = AudioContext::new() else {
                return;
            };
            let Ok(master) = ctx.create_gain() else {
                return;
            };
            let _ = master
                .gain()
                .set_value_at_time(if muted { 0.0 } else { volume }, ctx.current_time());
            let _ = master.connect_with_audio_node(&ctx.destination());

            // 1. 2s Pink Noise wind buffer -> bandpass 320Hz Q=0.8 -> gain 0.18
            let sr = ctx.sample_rate() as u32;
            let samples = generate_pink_noise_samples(sr, 2.0);
            if let Ok(buffer) = ctx.create_buffer(1, samples.len() as u32, sr as f32) {
                let _ = buffer.copy_to_channel(&samples, 0);
                if let Ok(src) = ctx.create_buffer_source()
                    && let Ok(filter) = ctx.create_biquad_filter()
                    && let Ok(wind_gain) = ctx.create_gain()
                {
                    src.set_buffer(Some(&buffer));
                    src.set_loop(true);
                    filter.set_type(BiquadFilterType::Bandpass);
                    let _ = filter
                        .frequency()
                        .set_value_at_time(320.0, ctx.current_time());
                    let _ = filter.q().set_value_at_time(0.8, ctx.current_time());
                    let _ = wind_gain.gain().set_value_at_time(0.18, ctx.current_time());
                    let _ = src.connect_with_audio_node(&filter);
                    let _ = filter.connect_with_audio_node(&wind_gain);
                    let _ = wind_gain.connect_with_audio_node(&master);
                    let _ = src.start_with_when(0.0);
                }
            }

            // 2. Distant circuit engine rumble: 38Hz sawtooth -> lowpass 110Hz -> gain 0.08
            let ambient_engine_gain = match ctx.create_gain() {
                Ok(g) => g,
                Err(_) => return,
            };
            let _ = ambient_engine_gain
                .gain()
                .set_value_at_time(0.08, ctx.current_time());
            if let Ok(osc) = ctx.create_oscillator()
                && let Ok(filter) = ctx.create_biquad_filter()
            {
                osc.set_type(OscillatorType::Sawtooth);
                let _ = osc.frequency().set_value_at_time(38.0, ctx.current_time());
                filter.set_type(BiquadFilterType::Lowpass);
                let _ = filter
                    .frequency()
                    .set_value_at_time(110.0, ctx.current_time());
                let _ = osc.connect_with_audio_node(&filter);
                let _ = filter.connect_with_audio_node(&ambient_engine_gain);
                let _ = ambient_engine_gain.connect_with_audio_node(&master);
                let _ = osc.start_with_when(0.0);
            }

            // 3. Server lab hum: 120Hz sine -> gain 0.04
            let server_gain = match ctx.create_gain() {
                Ok(g) => g,
                Err(_) => return,
            };
            let _ = server_gain
                .gain()
                .set_value_at_time(0.04, ctx.current_time());
            if let Ok(osc) = ctx.create_oscillator() {
                osc.set_type(OscillatorType::Sine);
                let _ = osc.frequency().set_value_at_time(120.0, ctx.current_time());
                let _ = osc.connect_with_audio_node(&server_gain);
                let _ = server_gain.connect_with_audio_node(&master);
                let _ = osc.start_with_when(0.0);
            }

            *slot.borrow_mut() = Some(Nodes {
                ctx,
                master,
                ambient_engine_gain,
                server_gain,
                drive_osc1: None,
                drive_osc2: None,
                drive_filter: None,
                drive_gain: None,
            });
        });
    }

    pub fn sync_audio_state(state: &AudioTargetState) {
        if state.muted {
            AUDIO_NODES.with(|slot| {
                if let Some(nodes) = slot.borrow_mut().as_mut() {
                    let _ =
                        nodes
                            .master
                            .gain()
                            .set_target_at_time(0.0, nodes.ctx.current_time(), 0.05);
                    stop_drive_nodes(nodes);
                }
            });
            return;
        }
        ensure_initialized(state.volume, false);
        AUDIO_NODES.with(|slot| {
            let mut guard = slot.borrow_mut();
            let Some(nodes) = guard.as_mut() else {
                return;
            };
            if nodes.ctx.state() == AudioContextState::Suspended {
                let _ = nodes.ctx.resume();
            }
            let now = nodes.ctx.current_time();
            let _ = nodes
                .master
                .gain()
                .set_target_at_time(state.volume, now, 0.05);
            let _ = nodes.ambient_engine_gain.gain().set_target_at_time(
                state.ambient_engine_gain as f32,
                now,
                0.2,
            );
            let _ =
                nodes
                    .server_gain
                    .gain()
                    .set_target_at_time(state.server_hum_gain as f32, now, 0.2);

            if state.driving_active {
                if nodes.drive_osc1.is_none()
                    && let (Ok(osc1), Ok(osc2), Ok(filter), Ok(gain)) = (
                        nodes.ctx.create_oscillator(),
                        nodes.ctx.create_oscillator(),
                        nodes.ctx.create_biquad_filter(),
                        nodes.ctx.create_gain(),
                    )
                {
                    osc1.set_type(OscillatorType::Sawtooth);
                    osc2.set_type(OscillatorType::Triangle);
                    let _ = osc1.frequency().set_value_at_time(70.0, now);
                    let _ = osc2.frequency().set_value_at_time(140.0, now);
                    filter.set_type(BiquadFilterType::Lowpass);
                    let _ = filter.frequency().set_value_at_time(350.0, now);
                    let _ = gain.gain().set_value_at_time(0.18, now);
                    let _ = osc1.connect_with_audio_node(&filter);
                    let _ = osc2.connect_with_audio_node(&filter);
                    let _ = filter.connect_with_audio_node(&gain);
                    let _ = gain.connect_with_audio_node(&nodes.master);
                    let _ = osc1.start_with_when(0.0);
                    let _ = osc2.start_with_when(0.0);
                    nodes.drive_osc1 = Some(osc1);
                    nodes.drive_osc2 = Some(osc2);
                    nodes.drive_filter = Some(filter);
                    nodes.drive_gain = Some(gain);
                }
                if let (Some(osc1), Some(osc2), Some(filter), Some(gain)) = (
                    &nodes.drive_osc1,
                    &nodes.drive_osc2,
                    &nodes.drive_filter,
                    &nodes.drive_gain,
                ) {
                    let _ = osc1.frequency().set_target_at_time(
                        state.drive_frequency as f32,
                        now,
                        0.03,
                    );
                    let _ = osc2.frequency().set_target_at_time(
                        (state.drive_frequency * 2.0) as f32,
                        now,
                        0.03,
                    );
                    let _ =
                        filter
                            .frequency()
                            .set_target_at_time(state.drive_cutoff as f32, now, 0.03);
                    let _ = gain
                        .gain()
                        .set_target_at_time(state.drive_gain as f32, now, 0.04);
                }
            } else {
                stop_drive_nodes(nodes);
            }
        });
    }

    fn stop_drive_nodes(nodes: &mut Nodes) {
        if let Some(osc) = nodes.drive_osc1.take() {
            let _ = osc.stop();
            let _ = osc.disconnect();
        }
        if let Some(osc) = nodes.drive_osc2.take() {
            let _ = osc.stop();
            let _ = osc.disconnect();
        }
        if let Some(f) = nodes.drive_filter.take() {
            let _ = f.disconnect();
        }
        if let Some(g) = nodes.drive_gain.take() {
            let _ = g.disconnect();
        }
    }

    pub fn play_one_shot(muted: bool, freq_start: f32, freq_end: f32, gain_peak: f32, dur: f64) {
        if muted {
            return;
        }
        AUDIO_NODES.with(|slot| {
            let guard = slot.borrow();
            let Some(nodes) = guard.as_ref() else {
                return;
            };
            let Ok(osc) = nodes.ctx.create_oscillator() else {
                return;
            };
            let Ok(gain) = nodes.ctx.create_gain() else {
                return;
            };
            let now = nodes.ctx.current_time();
            osc.set_type(OscillatorType::Triangle);
            let _ = osc.frequency().set_value_at_time(freq_start, now);
            let _ = osc
                .frequency()
                .exponential_ramp_to_value_at_time(freq_end.max(1.0), now + dur);
            let _ = gain.gain().set_value_at_time(gain_peak, now);
            let _ = gain
                .gain()
                .exponential_ramp_to_value_at_time(0.001, now + dur);
            let _ = osc.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(&nodes.master);
            let _ = osc.start_with_when(now);
            let _ = osc.stop_with_when(now + dur + 0.01);
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub mod web_audio {
    use super::*;

    pub fn read_initial_muted_pref() -> bool {
        true
    }
    pub fn write_muted_pref(_muted: bool) {}
    pub fn sync_audio_state(_state: &AudioTargetState) {}
    pub fn play_one_shot(_muted: bool, _fs: f32, _fe: f32, _gp: f32, _dur: f64) {}
}
