use leptos::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoxelPanelMaterial {
    #[default]
    Standard,
    Iron,
    DarkIron,
    Deepslate,
    Blueprint,
    Carbon,
    Redstone,
    Gold,
}

impl VoxelPanelMaterial {
    pub fn class_name(self) -> &'static str {
        match self {
            Self::Standard | Self::DarkIron => "voxel-panel",
            Self::Iron => "voxel-panel-iron",
            Self::Deepslate => "voxel-panel-deepslate",
            Self::Blueprint => "voxel-panel-blueprint",
            Self::Carbon => "voxel-panel voxel-mat-carbon",
            Self::Redstone => "voxel-panel voxel-mat-redstone",
            Self::Gold => "voxel-panel voxel-mat-iron border-amber-400",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoxelLampTone {
    #[default]
    Redstone,
    Emerald,
    Cyan,
    Amber,
    Off,
}

impl VoxelLampTone {
    pub fn class_name(self) -> &'static str {
        match self {
            Self::Redstone => "voxel-lamp-redstone",
            Self::Emerald => "voxel-lamp-emerald",
            Self::Cyan => "voxel-lamp-cyan",
            Self::Amber => "voxel-lamp-amber",
            Self::Off => "bg-[#16181e] border-[#383e4a]",
        }
    }
}

#[component]
pub fn VoxelStatusLamp(
    #[prop(optional)] tone: VoxelLampTone,
    #[prop(optional, into)] label: String,
    #[prop(optional)] pulse: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let pulse_class = if pulse { "animate-pulse" } else { "" };
    let lamp_class = format!("voxel-lamp {} {}", tone.class_name(), pulse_class);
    let wrapper_class = format!("inline-flex items-center gap-2 {class}");
    let has_label = !label.is_empty();

    view! {
        <div class=wrapper_class>
            <span class=lamp_class aria-hidden="true"></span>
            {has_label.then(|| {
                view! {
                    <span class="font-mono text-xs uppercase tracking-wider text-zinc-300">
                        {label}
                    </span>
                }
            })}
        </div>
    }
}

#[component]
pub fn VoxelPanel(
    #[prop(optional)] material: VoxelPanelMaterial,
    #[prop(optional, into)] title: String,
    #[prop(optional)] title_lamp: Option<VoxelLampTone>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let wrapper_class = format!("{} {class}", material.class_name());
    let has_title = !title.is_empty();

    view! {
        <div class=wrapper_class>
            {has_title.then(|| {
                view! {
                    <div class="voxel-titlebar">
                        <div class="flex items-center gap-2">
                            {title_lamp.map(|tone| view! { <VoxelStatusLamp tone=tone /> })}
                            <span class="font-pixel text-[10px] text-white tracking-wider uppercase mc-text-shadow">
                                {title}
                            </span>
                        </div>
                    </div>
                }
            })}
            <div class="p-4 sm:p-5">{children()}</div>
        </div>
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoxelButtonVariant {
    #[default]
    Stone,
    Gold,
    Red,
    Cyan,
    Emerald,
}

impl VoxelButtonVariant {
    fn class_name(self) -> &'static str {
        match self {
            Self::Stone => "voxel-btn",
            Self::Gold => "voxel-btn voxel-btn-gold",
            Self::Red => "voxel-btn voxel-btn-red",
            Self::Cyan => "voxel-btn voxel-btn-cyan",
            Self::Emerald => "voxel-btn voxel-btn-emerald",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoxelButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl VoxelButtonSize {
    fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "px-2.5 py-1.5 text-[9px]",
            Self::Md => "px-3.5 py-2 text-[10px]",
            Self::Lg => "px-5 py-2.5 text-[11px]",
        }
    }
}

#[component]
pub fn VoxelButton(
    #[prop(optional)] variant: VoxelButtonVariant,
    #[prop(optional)] size: VoxelButtonSize,
    #[prop(optional, into)] href: String,
    #[prop(optional)] external: bool,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] aria_label: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {} {class}", variant.class_name(), size.class_name());
    let has_aria = !aria_label.is_empty();

    if !href.is_empty() {
        let target = if external { Some("_blank") } else { None };
        let rel = if external {
            Some("noopener noreferrer")
        } else {
            None
        };
        let aria_opt = if has_aria { Some(aria_label) } else { None };
        let disabled_opt = if disabled { Some("true") } else { None };
        view! {
            <a
                href=href
                target=target
                rel=rel
                class=classes
                aria-label=aria_opt
                aria-disabled=disabled_opt
            >
                <span>{children()}</span>
            </a>
        }
        .into_any()
    } else {
        let aria_opt = if has_aria { Some(aria_label) } else { None };
        view! {
            <button
                type="button"
                class=classes
                disabled=disabled
                aria-label=aria_opt
            >
                <span>{children()}</span>
            </button>
        }
        .into_any()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoxelMaterial {
    Deepslate,
    Iron,
    #[default]
    DarkIron,
    Chrome,
    Copper,
    Redstone,
    Blueprint,
    Glass,
    Carbon,
}

impl VoxelMaterial {
    fn class_name(self) -> &'static str {
        match self {
            Self::Deepslate => "voxel-mat-deepslate",
            Self::Iron => "voxel-mat-iron",
            Self::DarkIron => "bg-[#1b1e24]",
            Self::Chrome => "voxel-mat-chrome",
            Self::Copper => "voxel-mat-copper",
            Self::Redstone => "voxel-mat-redstone",
            Self::Blueprint => "voxel-mat-blueprint",
            Self::Glass => "voxel-mat-glass",
            Self::Carbon => "voxel-mat-carbon",
        }
    }
}

#[component]
pub fn VoxelCard(
    #[prop(optional)] material: VoxelMaterial,
    #[prop(optional)] active: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let state_class = if active {
        "border-amber-400 shadow-[4px_4px_0_#000000,0_0_12px_rgba(245,158,11,0.25)]"
    } else {
        "border-[#3f4756] border-t-[#667285] border-l-[#667285] border-b-[#0e1014] border-r-[#0e1014] shadow-[3px_3px_0_#000000] hover:border-zinc-400"
    };
    let classes = format!(
        "relative p-5 transition-all {} border-3 {state_class} {class}",
        material.class_name()
    );

    view! {
        <div class=classes>
            <span class="absolute top-1 left-1 w-1 h-1 bg-white/30 pointer-events-none" aria-hidden="true"></span>
            <span class="absolute top-1 right-1 w-1 h-1 bg-black/40 pointer-events-none" aria-hidden="true"></span>
            <span class="absolute bottom-1 left-1 w-1 h-1 bg-white/10 pointer-events-none" aria-hidden="true"></span>
            <span class="absolute bottom-1 right-1 w-1 h-1 bg-black/60 pointer-events-none" aria-hidden="true"></span>
            {children()}
        </div>
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoxelBadgeTone {
    #[default]
    Neutral,
    Emerald,
    Cyan,
    Gold,
    Amber,
    Red,
    Redstone,
    Purple,
}

impl VoxelBadgeTone {
    fn class_name(self) -> &'static str {
        match self {
            Self::Neutral => "bg-[#16181e] text-zinc-300 border-[#383e4a]",
            Self::Emerald => "bg-[#0d2818] text-emerald-300 border-[#1b5e20]",
            Self::Cyan => "bg-[#082830] text-cyan-300 border-[#0d6070]",
            Self::Gold | Self::Amber => "bg-[#281c08] text-amber-300 border-[#6b4700]",
            Self::Red | Self::Redstone => "bg-[#2b0c10] text-red-300 border-[#6b141e]",
            Self::Purple => "bg-[#220c30] text-purple-300 border-[#531878]",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoxelBadgeSize {
    #[default]
    Sm,
    Md,
    Lg,
}

impl VoxelBadgeSize {
    fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "px-2 py-0.5 text-[8px]",
            Self::Md => "px-2.5 py-1 text-[9px]",
            Self::Lg => "px-3 py-1.5 text-[10px]",
        }
    }
}

#[component]
pub fn VoxelBadge(
    #[prop(optional)] tone: VoxelBadgeTone,
    #[prop(optional)] size: VoxelBadgeSize,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!(
        "inline-flex items-center gap-1.5 border font-mono uppercase tracking-wider {} {} {class}",
        tone.class_name(),
        size.class_name()
    );

    view! {
        <span class=classes style="box-shadow: inset 1px 1px 0px rgba(255,255,255,0.08);">
            <span>{children()}</span>
        </span>
    }
}

#[component]
pub fn VoxelDataScreen(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("voxel-data-screen p-4 text-xs font-mono leading-relaxed {class}");
    view! {
        <div class=classes>
            <div class="relative z-10">{children()}</div>
        </div>
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoxelTabItem {
    pub id: String,
    pub label: String,
    pub count: Option<usize>,
}

#[component]
pub fn VoxelTabs(
    tabs: Vec<VoxelTabItem>,
    active_tab: RwSignal<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let wrapper_class = format!(
        "flex flex-wrap items-center gap-1.5 p-1.5 bg-[#121418] border-2 border-[#2b303c] {class}"
    );

    view! {
        <div class=wrapper_class role="tablist">
            {tabs
                .into_iter()
                .map(|tab| {
                    let tab_id = tab.id.clone();
                    let tab_id_click = tab.id.clone();
                    let tab_id_cls = tab.id.clone();
                    let tab_id_aria = tab.id.clone();
                    let count = tab.count;
                    view! {
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || if active_tab.get() == tab_id_aria { "true" } else { "false" }
                            on:click=move |_| active_tab.set(tab_id_click.clone())
                            class=move || {
                                let is_active = active_tab.get() == tab_id_cls;
                                if is_active {
                                    "flex items-center gap-2 px-3 py-1.5 font-pixel text-[10px] uppercase transition-all bg-[#383e4a] border-2 border-t-[#667285] border-l-[#667285] border-b-[#14171c] border-r-[#14171c] text-white shadow-inner"
                                } else {
                                    "flex items-center gap-2 px-3 py-1.5 font-pixel text-[10px] uppercase transition-all bg-[#1f232b] border-2 border-t-[#424b5a] border-l-[#424b5a] border-b-[#0f1115] border-r-[#0f1115] text-zinc-400 hover:text-white hover:bg-[#282d38]"
                                }
                            }
                        >
                            <span>{tab.label}</span>
                            {count.map(|c| {
                                let id_cmp = tab_id.clone();
                                view! {
                                    <span class=move || {
                                        if active_tab.get() == id_cmp {
                                            "text-[8px] px-1 py-0.5 bg-black/50 text-amber-300"
                                        } else {
                                            "text-[8px] px-1 py-0.5 bg-black/30 text-zinc-500"
                                        }
                                    }>
                                        {c}
                                    </span>
                                }
                            })}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

#[component]
pub fn VoxelModal(
    is_open: RwSignal<bool>,
    #[prop(into)] title: String,
    #[prop(optional, into)] max_width: String,
    children: ChildrenFn,
) -> impl IntoView {
    let width_class = if max_width.is_empty() {
        "max-w-2xl".to_string()
    } else {
        max_width
    };
    let dialog_ref = NodeRef::<leptos::html::Div>::new();

    #[cfg(target_arch = "wasm32")]
    let saved_opener = StoredValue::new_local(None::<web_sys::HtmlElement>);

    let close_modal = move || {
        let _ = is_open.try_set(false);
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(opener) = saved_opener.try_update_value(|slot| slot.take()).flatten() {
                crate::components::focus::focus_element_after_frame(Some(opener));
            }
        }
    };

    #[cfg(target_arch = "wasm32")]
    {
        Effect::new(move |prev_open: Option<bool>| {
            let now_open = is_open.get();
            if now_open && prev_open != Some(true) {
                let opener = crate::components::focus::capture_active_element();
                let _ = saved_opener.try_set_value(opener);
                crate::components::focus::focus_first_after_frame(dialog_ref);
            } else if !now_open
                && prev_open == Some(true)
                && let Some(opener) = saved_opener.try_update_value(|slot| slot.take()).flatten()
            {
                crate::components::focus::focus_element_after_frame(Some(opener));
            }
            now_open
        });

        let _trap_handle = window_event_listener(leptos::ev::keydown, move |e| {
            if !is_open.try_get_untracked().unwrap_or(false) {
                return;
            }
            if e.key() == "Escape" {
                e.prevent_default();
                e.stop_propagation();
                close_modal();
                return;
            }
            if let Some(dialog) = dialog_ref.try_get_untracked().flatten() {
                crate::components::focus::trap_tab_within_dialog(&e, &dialog);
            }
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = &dialog_ref;

    let on_dialog_keydown = move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            e.stop_propagation();
            close_modal();
        }
    };

    let title_for_bar = title.clone();
    view! {
        <Show when=move || is_open.get()>
            <div
                node_ref=dialog_ref
                role="dialog"
                aria-modal="true"
                aria-label=title.clone()
                tabindex="-1"
                on:keydown=on_dialog_keydown
                class="fixed inset-0 z-50 flex items-center justify-center p-4"
            >
                <div
                    data-testid="voxel-modal-backdrop"
                    class="fixed inset-0 bg-black/85 backdrop-blur-sm"
                    on:click=move |_| close_modal()
                ></div>
                <div class=format!("relative z-10 w-full {width_class} voxel-panel-iron border-3 border-[#667285] max-h-[90vh] flex flex-col shadow-2xl")>
                    <div class="voxel-titlebar bg-[#222730] border-b-2 border-[#15171d] shrink-0">
                        <span class="font-pixel text-xs text-white uppercase tracking-wider">
                            {title_for_bar.clone()}
                        </span>
                        <button
                            type="button"
                            on:click=move |_| close_modal()
                            aria-label="Close dialog"
                            class="p-1 hover:bg-[#343b48] border border-transparent hover:border-zinc-500 text-zinc-300 hover:text-white transition-colors"
                        >
                            <IconX class="w-4 h-4" />
                        </button>
                    </div>
                    <div class="p-5 sm:p-6 overflow-y-auto flex-1 bg-[#171a20] space-y-4">
                        {children()}
                    </div>
                </div>
            </div>
        </Show>
    }
}

/* ---------- Original Pixel-Art Engineering Icons ---------- */

#[component]
pub fn VoxelRaceCarIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="2" y="7" width="12" height="3" fill="#D71D35" />
            <rect x="4" y="5" width="6" height="2" fill="#E8EBED" />
            <rect x="6" y="4" width="3" height="1" fill="#191B20" />
            <rect x="0" y="8" width="2" height="2" fill="#C8CDD2" />
            <rect x="14" y="6" width="2" height="4" fill="#C8CDD2" />
            <rect x="3" y="10" width="3" height="2" fill="#101115" />
            <rect x="11" y="10" width="3" height="2" fill="#101115" />
            <rect x="4" y="11" width="1" height="1" fill="#414750" />
            <rect x="12" y="11" width="1" height="1" fill="#414750" />
        </svg>
    }
}

#[component]
pub fn VoxelTyreIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="3" y="1" width="10" height="14" fill="#101115" />
            <rect x="1" y="3" width="14" height="10" fill="#101115" />
            <rect x="2" y="2" width="12" height="12" fill="#191B20" />
            <rect x="4" y="4" width="8" height="8" fill="#414750" />
            <rect x="6" y="6" width="4" height="4" fill="#E8EBED" />
            <rect x="7" y="2" width="2" height="1" fill="#D71D35" />
            <rect x="7" y="13" width="2" height="1" fill="#D71D35" />
        </svg>
    }
}

#[component]
pub fn VoxelTelemetryTowerIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="7" y="4" width="2" height="11" fill="#414750" />
            <rect x="4" y="13" width="8" height="2" fill="#262A31" />
            <rect x="5" y="7" width="6" height="1" fill="#C8CDD2" />
            <rect x="4" y="10" width="8" height="1" fill="#C8CDD2" />
            <rect x="7" y="2" width="2" height="2" fill="#22D3EE" />
            <rect x="6" y="0" width="4" height="1" fill="#22D3EE" opacity="0.6" />
            <rect x="3" y="1" width="1" height="3" fill="#22D3EE" opacity="0.4" />
            <rect x="12" y="1" width="1" height="3" fill="#22D3EE" opacity="0.4" />
        </svg>
    }
}

#[component]
pub fn VoxelAiChipIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="3" y="3" width="10" height="10" fill="#191B20" />
            <rect x="5" y="5" width="6" height="6" fill="#262A31" />
            <rect x="6" y="6" width="4" height="4" fill="#EABF52" />
            <rect x="1" y="5" width="2" height="1" fill="#C8CDD2" />
            <rect x="1" y="7" width="2" height="1" fill="#C8CDD2" />
            <rect x="1" y="9" width="2" height="1" fill="#C8CDD2" />
            <rect x="13" y="5" width="2" height="1" fill="#C8CDD2" />
            <rect x="13" y="7" width="2" height="1" fill="#C8CDD2" />
            <rect x="13" y="9" width="2" height="1" fill="#C8CDD2" />
            <rect x="5" y="1" width="1" height="2" fill="#C8CDD2" />
            <rect x="7" y="1" width="1" height="2" fill="#C8CDD2" />
            <rect x="9" y="1" width="1" height="2" fill="#C8CDD2" />
            <rect x="5" y="13" width="1" height="2" fill="#C8CDD2" />
            <rect x="7" y="13" width="1" height="2" fill="#C8CDD2" />
            <rect x="9" y="13" width="1" height="2" fill="#C8CDD2" />
        </svg>
    }
}

#[component]
pub fn VoxelDatabaseIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="2" y="2" width="12" height="3" fill="#414750" />
            <rect x="3" y="1" width="10" height="1" fill="#C8CDD2" />
            <rect x="11" y="3" width="2" height="1" fill="#34D399" />
            <rect x="2" y="6" width="12" height="3" fill="#262A31" />
            <rect x="3" y="5" width="10" height="1" fill="#414750" />
            <rect x="11" y="7" width="2" height="1" fill="#34D399" />
            <rect x="2" y="10" width="12" height="4" fill="#191B20" />
            <rect x="3" y="9" width="10" height="1" fill="#262A31" />
            <rect x="11" y="11" width="2" height="1" fill="#34D399" />
        </svg>
    }
}

#[component]
pub fn VoxelShieldIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="2" y="1" width="12" height="2" fill="#C8CDD2" />
            <rect x="2" y="3" width="12" height="6" fill="#D71D35" />
            <rect x="3" y="9" width="10" height="2" fill="#D71D35" />
            <rect x="4" y="11" width="8" height="2" fill="#D71D35" />
            <rect x="6" y="13" width="4" height="2" fill="#D71D35" />
            <rect x="7" y="15" width="2" height="1" fill="#D71D35" />
            <rect x="7" y="3" width="2" height="9" fill="#E8EBED" />
            <rect x="4" y="5" width="8" height="2" fill="#E8EBED" />
        </svg>
    }
}

#[component]
pub fn VoxelPortalIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="2" y="1" width="12" height="2" fill="#262A31" />
            <rect x="2" y="13" width="12" height="2" fill="#262A31" />
            <rect x="2" y="3" width="2" height="10" fill="#262A31" />
            <rect x="12" y="3" width="2" height="10" fill="#262A31" />
            <rect x="4" y="3" width="8" height="10" fill="#8B5CF6" />
            <rect x="5" y="4" width="6" height="8" fill="#A78BFA" />
            <rect x="6" y="6" width="4" height="4" fill="#C4B5FD" />
        </svg>
    }
}

#[component]
pub fn VoxelWrenchIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="10" y="1" width="4" height="2" fill="#C8CDD2" />
            <rect x="13" y="3" width="2" height="4" fill="#C8CDD2" />
            <rect x="8" y="3" width="2" height="2" fill="#C8CDD2" />
            <rect x="9" y="5" width="2" height="2" fill="#C8CDD2" />
            <rect x="7" y="7" width="3" height="3" fill="#8E8E93" />
            <rect x="5" y="9" width="3" height="3" fill="#8E8E93" />
            <rect x="3" y="11" width="3" height="3" fill="#8E8E93" />
            <rect x="1" y="13" width="3" height="3" fill="#414750" />
        </svg>
    }
}

#[component]
pub fn VoxelMissionFlagIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="2" y="1" width="2" height="14" fill="#C8CDD2" />
            <rect x="1" y="14" width="4" height="2" fill="#414750" />
            <rect x="4" y="2" width="10" height="6" fill="#FFAA00" />
            <rect x="6" y="2" width="2" height="3" fill="#101115" />
            <rect x="10" y="2" width="2" height="3" fill="#101115" />
            <rect x="4" y="5" width="2" height="3" fill="#101115" />
            <rect x="8" y="5" width="2" height="3" fill="#101115" />
            <rect x="12" y="5" width="2" height="3" fill="#101115" />
        </svg>
    }
}

#[component]
pub fn VoxelVerifiedCheckIcon(
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 16 16" shape-rendering="crispEdges" class=class aria-hidden="true">
            <rect x="1" y="1" width="14" height="14" fill="#121418" />
            <rect x="2" y="2" width="12" height="12" fill="#15803D" />
            <rect x="4" y="8" width="2" height="2" fill="#FFFFFF" />
            <rect x="6" y="10" width="2" height="2" fill="#FFFFFF" />
            <rect x="8" y="8" width="2" height="2" fill="#FFFFFF" />
            <rect x="10" y="6" width="2" height="2" fill="#FFFFFF" />
            <rect x="12" y="4" width="2" height="2" fill="#FFFFFF" />
        </svg>
    }
}

/* ---------- Minimal Inline UI Line Icons (Zero JS Runtime Deps) ---------- */

#[component]
pub fn IconTerminal(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" stroke-linejoin="miter" class=class aria-hidden="true">
            <polyline points="4 17 10 11 4 5" />
            <line x1="12" y1="19" x2="20" y2="19" />
        </svg>
    }
}

#[component]
pub fn IconChevronDown(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" class=class aria-hidden="true">
            <polyline points="6 9 12 15 18 9" />
        </svg>
    }
}

#[component]
pub fn IconChevronRight(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" class=class aria-hidden="true">
            <polyline points="9 18 15 12 9 6" />
        </svg>
    }
}

#[component]
pub fn IconMenu(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" class=class aria-hidden="true">
            <line x1="4" y1="6" x2="20" y2="6" />
            <line x1="4" y1="12" x2="20" y2="12" />
            <line x1="4" y1="18" x2="20" y2="18" />
        </svg>
    }
}

#[component]
pub fn IconX(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" class=class aria-hidden="true">
            <line x1="18" y1="6" x2="6" y2="18" />
            <line x1="6" y1="6" x2="18" y2="18" />
        </svg>
    }
}

#[component]
pub fn IconSparkles(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <path d="M12 3l1.9 5.8L20 11l-6.1 2.2L12 19l-1.9-5.8L4 11l6.1-2.2L12 3z" />
        </svg>
    }
}

#[component]
pub fn IconBox(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <path d="M21 8l-9-5-9 5v8l9 5 9-5V8z" />
            <polyline points="3 8 12 13 21 8" />
            <line x1="12" y1="13" x2="12" y2="21" />
        </svg>
    }
}

#[component]
pub fn IconFileText(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <path d="M14 2H6v20h12V8l-4-6z" />
            <line x1="8" y1="13" x2="16" y2="13" />
            <line x1="8" y1="17" x2="14" y2="17" />
        </svg>
    }
}

#[component]
pub fn IconShield(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <path d="M12 2l8 4v6c0 5-3.5 9-8 10-4.5-1-8-5-8-10V6l8-4z" />
        </svg>
    }
}

#[component]
pub fn IconSend(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <line x1="22" y1="2" x2="11" y2="13" />
            <polygon points="22 2 15 22 11 13 2 9 22 2" />
        </svg>
    }
}

#[component]
pub fn IconTrash(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <polyline points="3 6 5 6 21 6" />
            <path d="M8 6V4h8v2M19 6l-1 14H6L5 6" />
        </svg>
    }
}

#[component]
pub fn IconArrowUpRight(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <line x1="7" y1="17" x2="17" y2="7" />
            <polyline points="7 7 17 7 17 17" />
        </svg>
    }
}

#[component]
pub fn IconMapPin(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <path d="M12 21s-6-5.6-6-10a6 6 0 1 1 12 0c0 4.4-6 10-6 10z" />
            <circle cx="12" cy="11" r="2" />
        </svg>
    }
}

#[component]
pub fn IconMail(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class=class aria-hidden="true">
            <rect x="3" y="5" width="18" height="14" />
            <polyline points="3 7 12 13 21 7" />
        </svg>
    }
}

#[component]
pub fn IconNavGlyph(kind: &'static str, #[prop(optional, into)] class: String) -> impl IntoView {
    let path_data = match kind {
        "cpu" => "M9 3v2M15 3v2M9 19v2M15 19v2M3 9h2M3 15h2M19 9h2M19 15h2M7 7h10v10H7z",
        "globe" => "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 0v20M2 12h20",
        "target" => {
            "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 4a6 6 0 1 0 0 12 6 6 0 0 0 0-12zm0 4a2 2 0 1 0 0 4 2 2 0 0 0 0-4z"
        }
        "activity" => "M22 12h-4l-3 9L9 3l-3 9H2",
        "user" => "M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
        "mail" => "M3 5h18v14H3zM3 7l9 6 9-6",
        "wrench" => {
            "M14.7 6.3a4 4 0 0 0-5.4 5.4L4 17l3 3 5.3-5.3a4 4 0 0 0 5.4-5.4l-2.3 2.3-2-2 1.3-3.3z"
        }
        "flame" => {
            "M12 2c2.5 4 6 6.5 6 11a6 6 0 0 1-12 0c0-3 2-5.5 4-8 0 2 1.5 3 2 3 0-2.5 0-4 0-6z"
        }
        "zap" => "M13 2L3 14h8l-1 8 10-12h-8l1-8z",
        "film" => "M3 5h18v14H3zM8 5v14M16 5v14M3 10h5M16 10h5M3 14h5M16 14h5",
        "shield" => "M12 2l8 4v6c0 5-3.5 9-8 10-4.5-1-8-5-8-10V6l8-4z",
        "compass" => "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm4 6l-2 6-6 2 2-6 6-2z",
        "file" => "M14 2H6v20h12V8l-4-6zm-6 11h8m-8 4h6",
        "fingerprint" => "M12 11v4m-4-3a4 4 0 1 1 8 0v4m-6-8a6 6 0 1 1 10 4m-12 0a8 8 0 0 1 14-5",
        "github" => {
            "M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-2c-3 .7-3.6-1.4-3.6-1.4-.5-1.2-1.2-1.5-1.2-1.5-1-.7.1-.7.1-.7 1 .1 1.6 1 1.6 1 1 1.6 2.5 1.1 3.1.8.1-.7.4-1.1.7-1.4-2.4-.3-4.9-1.2-4.9-5.3 0-1.2.4-2.1 1.1-2.9-.1-.3-.5-1.4.1-2.9 0 0 .9-.3 3 1.1a10 10 0 0 1 5.4 0c2-1.4 3-1.1 3-1.1.6 1.5.2 2.6.1 2.9.7.8 1.1 1.7 1.1 2.9 0 4.1-2.5 5-4.9 5.3.4.3.7 1 .7 2v2.9c0 .3.2.6.7.5A10 10 0 0 0 12 2z"
        }
        "linkedin" => {
            "M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-4 0v7h-4v-7a6 6 0 0 1 6-6zM2 9h4v12H2zM4 2a2 2 0 1 1 0 4 2 2 0 0 1 0-4z"
        }
        _ => "M4 17l6-6-6-6m8 14h8",
    };

    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" stroke-linejoin="miter" class=class aria-hidden="true">
            <path d=path_data />
        </svg>
    }
}
