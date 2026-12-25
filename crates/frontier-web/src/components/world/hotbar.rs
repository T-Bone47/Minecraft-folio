use crate::components::world::bridge::{
    InboundCommand, WorldUiState, dispatch_command, focus_world_canvas,
};
use crate::state::AppState;
use leptos::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct HotbarItem {
    pub key: &'static str,
    pub label: &'static str,
    pub sublabel: &'static str,
    pub icon: &'static str,
    pub facility_id: Option<&'static str>,
    pub is_map: bool,
    pub is_directory: bool,
}

pub const HOTBAR_ITEMS: &[HotbarItem] = &[
    HotbarItem {
        key: "1",
        label: "TELEMETRY",
        sublabel: "Race Control Tower",
        icon: "TEL",
        facility_id: Some("telemetry"),
        is_map: false,
        is_directory: false,
    },
    HotbarItem {
        key: "2",
        label: "SIMULATION",
        sublabel: "Lap-Time Solver",
        icon: "SIM",
        facility_id: Some("simulation"),
        is_map: false,
        is_directory: false,
    },
    HotbarItem {
        key: "3",
        label: "RACEMIND",
        sublabel: "Race Engineering Garage",
        icon: "GAR",
        facility_id: Some("garage"),
        is_map: false,
        is_directory: false,
    },
    HotbarItem {
        key: "4",
        label: "RACE MANAGER",
        sublabel: "Team Operations HQ",
        icon: "OPS",
        facility_id: Some("operations"),
        is_map: false,
        is_directory: false,
    },
    HotbarItem {
        key: "5",
        label: "MAP",
        sublabel: "Cartographer Campus Map",
        icon: "MAP",
        facility_id: None,
        is_map: true,
        is_directory: false,
    },
    HotbarItem {
        key: "6",
        label: "PROJECTS",
        sublabel: "Canonical Inventory [I]",
        icon: "PRJ",
        facility_id: None,
        is_map: false,
        is_directory: true,
    },
    HotbarItem {
        key: "7",
        label: "AI LAB",
        sublabel: "EA FC & VyaparPulse",
        icon: "AI",
        facility_id: Some("aiml"),
        is_map: false,
        is_directory: false,
    },
    HotbarItem {
        key: "8",
        label: "HQ",
        sublabel: "Engineering HQ & Profile",
        icon: "HQ",
        facility_id: Some("hq"),
        is_map: false,
        is_directory: false,
    },
];

pub fn activate_hotbar_slot(index: usize, ui: WorldUiState, app_state: &AppState) {
    let Some(item) = HOTBAR_ITEMS.get(index) else {
        return;
    };
    ui.active_slot.set(index);
    dispatch_command(InboundCommand::StopDroneTour);
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element())
            && let Some(html) = wasm_bindgen::JsCast::dyn_ref::<web_sys::HtmlElement>(&el)
        {
            let _ = html.blur();
        }
    }
    if item.is_map {
        app_state.minimap_open.update(|v| *v = !*v);
        return;
    }
    if item.is_directory {
        app_state.directory_open.set(true);
        return;
    }
    if let Some(fac_id) = item.facility_id {
        match fac_id {
            "telemetry" => app_state.unlock_advancement("TELEMETRY_UPLINK"),
            "simulation" => app_state.unlock_advancement("LAP_SOLVER"),
            "operations" => app_state.unlock_advancement("PIT_STRATEGIST"),
            "aiml" => app_state.unlock_advancement("AI_ARCHITECT"),
            _ => {}
        }
        ui.active_facility_id.set(Some(fac_id.to_string()));
        dispatch_command(InboundCommand::FlyToFacility(fac_id.to_string()));
        focus_world_canvas();
    }
}

#[component]
pub fn WorldHotbar(ui: WorldUiState) -> impl IntoView {
    let app_state = expect_context::<AppState>();

    view! {
        <div class="flex flex-col items-center gap-2 pb-12 sm:pb-1">
            <div class="hidden sm:flex items-center justify-between w-full max-w-sm px-2 font-mono text-[10px]">
                <div class="flex items-center gap-1.5">
                    <span class="w-1.5 h-1.5 bg-emerald-400 inline-block"></span>
                    <span class="text-zinc-300 font-pixel text-[8px]">"ENGINEERING STATUS:"</span>
                </div>
                <div class="flex items-center gap-1 text-[9px]">
                    <span class="text-emerald-400 font-bold bg-emerald-950/80 px-1.5 py-0.5 border border-emerald-700/60">"SYS: READY"</span>
                    <span class="text-sky-400 font-bold bg-sky-950/80 px-1.5 py-0.5 border border-sky-700/60">"SIM: READY"</span>
                    <span class="text-amber-400 font-bold bg-amber-950/80 px-1.5 py-0.5 border border-amber-700/60">"TEL: LIVE"</span>
                </div>
            </div>

            <div class="hidden sm:flex w-full max-w-sm h-1.5 bg-zinc-900 border border-zinc-700 relative overflow-hidden items-center px-0.5 gap-1">
                <div class="h-0.5 bg-emerald-400 flex-1"></div>
                <div class="h-0.5 bg-sky-400 flex-1"></div>
                <div class="h-0.5 bg-amber-400 flex-1"></div>
                <div class="h-0.5 bg-purple-400 flex-1"></div>
            </div>

            <div class="frontier-hotbar pointer-events-auto flex items-center gap-1.5 p-1.5 bg-zinc-900/90 border-2 border-zinc-700 shadow-2xl">
                {HOTBAR_ITEMS
                    .iter()
                    .enumerate()
                    .map(|(idx, item)| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| activate_hotbar_slot(idx, ui, &app_state)
                                class=move || {
                                    if ui.active_slot.get() == idx {
                                        "mc-slot mc-slot-active flex flex-col items-center justify-center relative cursor-pointer"
                                    } else {
                                        "mc-slot flex flex-col items-center justify-center relative cursor-pointer"
                                    }
                                }
                                title={format!("{} ({})", item.label, item.sublabel)}
                                aria-label={format!("{} ({})", item.label, item.sublabel)}
                            >
                                <span class="font-pixel text-[8px] leading-none text-zinc-100">{item.icon}</span>
                                <span class="absolute bottom-0.5 right-1 font-pixel text-[7px] text-amber-300">
                                    {item.key}
                                </span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="font-pixel text-[9px] text-amber-300 drop-shadow text-center">
                {move || {
                    let idx = ui.active_slot.get();
                    let item = HOTBAR_ITEMS.get(idx).unwrap_or(&HOTBAR_ITEMS[0]);
                    format!("[{}] {} — {}", item.key, item.label, item.sublabel)
                }}
            </div>
        </div>
    }
}
