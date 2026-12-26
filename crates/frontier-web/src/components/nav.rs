use crate::components::voxel_ui::{
    IconBox, IconChevronDown, IconFileText, IconMenu, IconNavGlyph, IconShield, IconSparkles, IconX,
};
use frontier_data::{ROLE_RESUMES, SITE_ASSETS, SITE_IDENTITY_DATA};
use leptos::html;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

struct DesktopLink {
    href: &'static str,
    label: &'static str,
}

struct NavLink {
    href: &'static str,
    label: &'static str,
    icon: &'static str,
}

struct MoreLink {
    href: &'static str,
    label: &'static str,
    icon: &'static str,
    desc: &'static str,
}

const PRIMARY_LINKS: [DesktopLink; 4] = [
    DesktopLink {
        href: "/work",
        label: "SYSTEMS",
    },
    DesktopLink {
        href: "/multiverse",
        label: "MULTIVERSE",
    },
    DesktopLink {
        href: "/roleforge",
        label: "ROLEFORGE",
    },
    DesktopLink {
        href: "/experience",
        label: "EXPERIENCE",
    },
];

const SECONDARY_LINKS: [DesktopLink; 2] = [
    DesktopLink {
        href: "/about",
        label: "ABOUT",
    },
    DesktopLink {
        href: "/contact",
        label: "CONTACT",
    },
];

const MORE_ITEMS: [MoreLink; 18] = [
    MoreLink {
        href: "/cli",
        label: "QUAKE CLI SHELL (~)",
        icon: "terminal",
        desc: "Interactive Unix & voxel terminal with auto-complete",
    },
    MoreLink {
        href: "/garage",
        label: "F1 GARAGE & SETUP",
        icon: "wrench",
        desc: "Aero wing angles, ground effect rake & lap simulation",
    },
    MoreLink {
        href: "/strategy",
        label: "RACE STRATEGY SIM",
        icon: "flame",
        desc: "Monte Carlo 53-lap tire degradation & pit stop optimizer",
    },
    MoreLink {
        href: "/telemetry",
        label: "FASTF1 OVERLAY",
        icon: "activity",
        desc: "Real F1 GPS telemetry overlay & ghost lap",
    },
    MoreLink {
        href: "/chaos",
        label: "CHAOS STRESS LAB",
        icon: "zap",
        desc: "10,000 eps burst & fault injection lab",
    },
    MoreLink {
        href: "/summary",
        label: "1-PAGE SUMMARY",
        icon: "file",
        desc: "Printable single-page recruiter summary & PDF",
    },
    MoreLink {
        href: "/dossier",
        label: "HIRING DOSSIER",
        icon: "file",
        desc: "1-Click hiring committee 2-page briefing (PDF)",
    },
    MoreLink {
        href: "/silicon",
        label: "VOXEL SILICON",
        icon: "cpu",
        desc: "Redstone-to-silicon logic gates & vehicle ALU",
    },
    MoreLink {
        href: "/proofcast",
        label: "PROOFCAST",
        icon: "film",
        desc: "Interactive 60s engineering documentary",
    },
    MoreLink {
        href: "/forge",
        label: "SYSTEMS FORGE",
        icon: "cpu",
        desc: "Executable software architecture builder",
    },
    MoreLink {
        href: "/handoff",
        label: "FRONTIER HANDOFF",
        icon: "user",
        desc: "Join a project as an engineer · ownership, decisions, reviews",
    },
    MoreLink {
        href: "/sourcecore",
        label: "SOURCECORE VAULT",
        icon: "fingerprint",
        desc: "Execute pinned original Python source from real projects",
    },
    MoreLink {
        href: "/observatory",
        label: "LIVE PULSE",
        icon: "activity",
        desc: "5-repository GitHub observatory",
    },
    MoreLink {
        href: "/",
        label: "HOME OVERVIEW",
        icon: "terminal",
        desc: "Portfolio summary & story",
    },
    MoreLink {
        href: "/roleforge?tab=defense",
        label: "DEFENSE ARENA",
        icon: "shield",
        desc: "Challenge engineering claims",
    },
    MoreLink {
        href: "/visit",
        label: "FIELD GUIDE",
        icon: "compass",
        desc: "3D campus visitor guide",
    },
    MoreLink {
        href: "/about",
        label: "ABOUT ASISH",
        icon: "user",
        desc: "Engineering philosophy & background",
    },
    MoreLink {
        href: "/contact",
        label: "CONTACT DOSSIER",
        icon: "mail",
        desc: "Direct communication uplink",
    },
];

const MOBILE_PORTALS: [NavLink; 11] = [
    NavLink {
        href: "/",
        label: "HOME",
        icon: "terminal",
    },
    NavLink {
        href: "/proofcast",
        label: "PROOFCAST",
        icon: "film",
    },
    NavLink {
        href: "/forge",
        label: "FORGE",
        icon: "cpu",
    },
    NavLink {
        href: "/observatory",
        label: "LIVE PULSE",
        icon: "activity",
    },
    NavLink {
        href: "/work",
        label: "SYSTEMS",
        icon: "cpu",
    },
    NavLink {
        href: "/multiverse",
        label: "MULTIVERSE",
        icon: "globe",
    },
    NavLink {
        href: "/roleforge",
        label: "ROLEFORGE",
        icon: "target",
    },
    NavLink {
        href: "/experience",
        label: "EXPERIENCE",
        icon: "activity",
    },
    NavLink {
        href: "/about",
        label: "ABOUT",
        icon: "user",
    },
    NavLink {
        href: "/contact",
        label: "CONTACT",
        icon: "mail",
    },
    NavLink {
        href: "/visit",
        label: "FIELD GUIDE",
        icon: "compass",
    },
];

fn link_is_active(current: &str, href: &str) -> bool {
    if current == href {
        return true;
    }
    if href == "/" {
        return false;
    }
    current
        .strip_prefix(href)
        .is_some_and(|rest| rest.starts_with('/'))
}

#[component]
pub fn PortfolioNav() -> impl IntoView {
    let location = use_location();
    let pathname = Memo::new(move |_| location.pathname.get());
    view! { <PortfolioNavView current_path=pathname /> }
}

#[component]
fn PortfolioNavView(current_path: Memo<String>) -> impl IntoView {
    let mobile_open = RwSignal::new(false);
    let more_open = RwSignal::new(false);
    let more_ref = NodeRef::<html::Div>::new();
    let more_btn_ref = NodeRef::<html::Button>::new();
    let mobile_btn_ref = NodeRef::<html::Button>::new();

    #[cfg(target_arch = "wasm32")]
    {
        use crate::components::focus;
        use wasm_bindgen::JsCast;

        let _keydown_handle = window_event_listener(leptos::ev::keydown, move |e| {
            if e.key() != "Escape" || e.default_prevented() || focus::has_open_modal_dialog() {
                return;
            }
            if mobile_open.try_get_untracked().unwrap_or(false) {
                mobile_open.set(false);
                focus::focus_button_after_frame(mobile_btn_ref);
            } else if more_open.try_get_untracked().unwrap_or(false) {
                more_open.set(false);
                focus::focus_button_after_frame(more_btn_ref);
            }
        });

        let _mousedown_handle = window_event_listener(leptos::ev::mousedown, move |e| {
            if !more_open.try_get_untracked().unwrap_or(false) || focus::has_open_modal_dialog() {
                return;
            }
            if let Some(container) = more_ref.try_get_untracked().flatten() {
                let target_inside = e
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                    .is_some_and(|node| container.contains(Some(&node)));
                if !target_inside {
                    more_open.set(false);
                }
            }
        });
    }

    let brand_name = SITE_IDENTITY_DATA.name.clone();
    let resume_pdf = SITE_ASSETS.resume_pdf.to_string();
    let resumes = ROLE_RESUMES.clone();
    let mobile_resumes = resumes.clone();

    view! {
        <nav
            aria-label="Primary navigation"
            class="border-b-4 border-[#121214] bg-[#222226] sticky top-0 z-40 shadow-[0_4px_0_#000000]"
        >
            <div class="w-full max-w-[1600px] mx-auto h-16 pl-2.5 sm:pl-6 pr-[52px] xl:pr-[120px] flex items-center justify-between gap-1.5 sm:gap-3 min-w-0">
                <a href="/" class="flex items-center gap-1.5 sm:gap-2.5 group shrink min-[420px]:shrink-0 min-w-0">
                    <div class="w-4 h-4 min-[360px]:w-5 min-[360px]:h-5 bg-[#ff8000] border-2 border-white/60 shadow-[inset_1px_1px_0_#ffb866,inset_-1px_-1px_0_#663000,2px_2px_0_#000] group-hover:rotate-12 transition-transform shrink-0" aria-hidden="true"></div>
                    <div class="min-w-0">
                        <div class="font-pixel text-[7px] min-[320px]:text-[8px] min-[360px]:text-[10px] sm:text-xs text-white mc-text-shadow tracking-wider whitespace-nowrap group-hover:text-[#ff8000] transition-colors">
                            {brand_name}
                        </div>
                        <div class="text-[10px] font-mono text-zinc-300 tracking-wider uppercase whitespace-nowrap hidden 2xl:block mt-0.5">
                            "AI / ML · SOFTWARE ENGINEERING"
                        </div>
                    </div>
                </a>

                <div class="hidden xl:flex items-center gap-1.5 font-mono text-xs">
                    {PRIMARY_LINKS
                        .iter()
                        .map(|link| {
                            let href = link.href;
                            let label = link.label;
                            view! {
                                <a
                                    href=href
                                    aria-current=move || {
                                        link_is_active(&current_path.get(), href).then_some("page")
                                    }
                                    class=move || {
                                        if link_is_active(&current_path.get(), href) {
                                            "h-8 px-2 2xl:px-2.5 text-[10px] 2xl:text-[11px] font-pixel flex items-center justify-center transition-all mc-btn-stone !bg-[#7a7a80] !border-white text-yellow-300 mc-text-shadow"
                                        } else {
                                            "h-8 px-2 2xl:px-2.5 text-[10px] 2xl:text-[11px] font-pixel flex items-center justify-center transition-all mc-btn-stone text-zinc-200 hover:text-white"
                                        }
                                    }
                                >
                                    <span>{label}</span>
                                </a>
                            }
                        })
                        .collect_view()}

                    <div class="hidden 2xl:flex items-center gap-1.5">
                        {SECONDARY_LINKS
                            .iter()
                            .map(|link| {
                                let href = link.href;
                                let label = link.label;
                                view! {
                                    <a
                                        href=href
                                        aria-current=move || {
                                            (current_path.get() == href).then_some("page")
                                        }
                                        class=move || {
                                            if current_path.get() == href {
                                                "h-8 px-2.5 text-[11px] font-pixel flex items-center justify-center transition-all mc-btn-stone !bg-[#7a7a80] !border-white text-yellow-300 mc-text-shadow"
                                            } else {
                                                "h-8 px-2.5 text-[11px] font-pixel flex items-center justify-center transition-all mc-btn-stone text-zinc-200 hover:text-white"
                                            }
                                        }
                                    >
                                        <span>{label}</span>
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="relative" node_ref=more_ref>
                        <button
                            node_ref=more_btn_ref
                            type="button"
                            on:click=move |_| more_open.update(|v| *v = !*v)
                            aria-haspopup="true"
                            aria-expanded=move || if more_open.get() { "true" } else { "false" }
                            class=move || {
                                if more_open.get() {
                                    "h-8 px-2 2xl:px-2.5 text-[10px] 2xl:text-[11px] font-pixel flex items-center gap-1.5 transition-all mc-btn-stone !bg-[#7a7a80] text-yellow-300 mc-text-shadow"
                                } else {
                                    "h-8 px-2 2xl:px-2.5 text-[10px] 2xl:text-[11px] font-pixel flex items-center gap-1.5 transition-all mc-btn-stone text-zinc-200 hover:text-white"
                                }
                            }
                        >
                            <span>"MORE"</span>
                            <IconChevronDown class="w-3.5 h-3.5" />
                        </button>

                        <Show when=move || more_open.get()>
                            <div
                                data-testid="nav-more-menu"
                                class="absolute right-0 top-full mt-1.5 w-72 max-h-[80vh] overflow-y-auto mc-gui-box p-2.5 shadow-2xl z-50 border-2 border-[#52525b] space-y-1"
                            >
                                <div class="px-2 py-1 text-[11px] font-pixel text-zinc-300 border-b border-zinc-800">
                                    "PORTFOLIO DIRECTORY"
                                </div>
                                {MORE_ITEMS
                                    .iter()
                                    .map(|item| {
                                        view! {
                                            <a
                                                href=item.href
                                                on:click=move |_| more_open.set(false)
                                                class="block p-2 border border-transparent hover:border-zinc-700 hover:bg-[#2a2a30] transition-colors group"
                                            >
                                                <div class="flex items-center gap-2">
                                                    <IconNavGlyph kind=item.icon class="w-4 h-4 text-[#ff8000] shrink-0" />
                                                    <span class="font-pixel text-[11px] text-white group-hover:text-yellow-300 mc-text-shadow">
                                                        {item.label}
                                                    </span>
                                                </div>
                                                <div class="text-xs font-mono text-zinc-400 pl-6 mt-0.5">
                                                    {item.desc}
                                                </div>
                                            </a>
                                        }
                                    })
                                    .collect_view()}

                                <div class="pt-1.5 border-t border-zinc-800 space-y-1">
                                    <a
                                        href="/dossier"
                                        on:click=move |_| more_open.set(false)
                                        class="flex items-center gap-2 p-2 border border-yellow-800/60 hover:bg-yellow-950/60 transition-colors text-yellow-200 hover:text-white"
                                    >
                                        <IconFileText class="w-4 h-4 text-yellow-400 shrink-0" />
                                        <span class="font-pixel text-[11px]">"1-CLICK HIRING DOSSIER (PDF)"</span>
                                    </a>
                                    <a
                                        href=resume_pdf.clone()
                                        download="Asish_Oliver_M_Resume.pdf"
                                        on:click=move |_| more_open.set(false)
                                        class="flex items-center gap-2 p-2 border border-sky-800/60 hover:bg-sky-950/60 transition-colors text-sky-200 hover:text-white"
                                    >
                                        <IconFileText class="w-4 h-4 text-sky-400 shrink-0" />
                                        <span class="font-pixel text-[11px]">"DOWNLOAD RESUME (PDF)"</span>
                                    </a>
                                    <div class="grid grid-cols-2 gap-1.5 pt-0.5">
                                        {resumes
                                            .iter()
                                            .map(|resume| {
                                                view! {
                                                    <a
                                                        href=resume.pdf_href.clone()
                                                        download=resume.file_name.clone()
                                                        on:click=move |_| more_open.set(false)
                                                        class="flex items-center justify-center gap-1.5 px-2 py-1.5 border border-zinc-700 hover:border-sky-500 hover:bg-sky-950/50 transition-colors text-sky-300 hover:text-white"
                                                    >
                                                        <IconFileText class="w-3 h-3 shrink-0" />
                                                        <span class="font-pixel text-[9px] truncate">{resume.short_label.clone()}</span>
                                                    </a>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            </div>
                        </Show>
                    </div>
                </div>

                <div class="flex items-center gap-2 shrink-0">
                    <a
                        href="/recruiter"
                        class="hidden sm:flex mc-btn-emerald h-8 px-2.5 2xl:px-3 text-[10px] 2xl:text-[11px] font-pixel items-center gap-1.5 shrink-0"
                        title="Recruiter 30-second evidence briefing"
                    >
                        <IconSparkles class="w-3.5 h-3.5 text-emerald-200 shrink-0" />
                        <span>"RECRUITER"</span>
                    </a>

                    <a
                        href="/world"
                        aria-label="Enter 3D World"
                        class="mc-btn-gold h-9 px-2 sm:px-2.5 2xl:px-3 text-[10px] 2xl:text-[11px] font-pixel flex items-center justify-center gap-1.5 shrink-0 whitespace-nowrap shadow-[0_0_12px_rgba(255,128,0,0.4)]"
                        title="Launch interactive 3D voxel campus"
                    >
                        <IconBox class="w-3.5 h-3.5 text-white shrink-0" />
                        <span class="hidden md:inline">"ENTER 3D WORLD"</span>
                        <span class="hidden min-[420px]:inline md:hidden">"3D WORLD"</span>
                    </a>

                    <button
                        node_ref=mobile_btn_ref
                        type="button"
                        on:click=move |_| mobile_open.update(|v| *v = !*v)
                        aria-label="Toggle navigation menu"
                        aria-expanded=move || if mobile_open.get() { "true" } else { "false" }
                        aria-controls="mobile-nav-drawer"
                        class="xl:hidden mc-btn-stone h-11 w-11 flex items-center justify-center p-0 shrink-0"
                    >
                        {move || {
                            if mobile_open.get() {
                                view! { <IconX class="w-4 h-4" /> }.into_any()
                            } else {
                                view! { <IconMenu class="w-4 h-4" /> }.into_any()
                            }
                        }}
                    </button>
                </div>
            </div>

            <Show when=move || mobile_open.get()>
                <div
                    id="mobile-nav-drawer"
                    class="xl:hidden border-t-2 border-[#121214] bg-[#1a1a1e] p-4 space-y-3 font-mono text-xs shadow-2xl overflow-x-hidden"
                >
                    <div class="text-[11px] font-pixel text-zinc-300 uppercase tracking-wider px-1">
                        "CANONICAL PORTALS"
                    </div>
                    <div class="grid grid-cols-2 gap-2">
                        {MOBILE_PORTALS
                            .iter()
                            .map(|link| {
                                let href = link.href;
                                let label = link.label;
                                let icon = link.icon;
                                view! {
                                    <a
                                        href=href
                                        aria-current=move || {
                                            (current_path.get() == href).then_some("page")
                                        }
                                        on:click=move |_| mobile_open.set(false)
                                        class=move || {
                                            if current_path.get() == href {
                                                "p-2.5 text-[10px] font-pixel flex items-center gap-2 transition-all min-w-0 mc-btn-stone !border-white text-yellow-300"
                                            } else {
                                                "p-2.5 text-[10px] font-pixel flex items-center gap-2 transition-all min-w-0 mc-btn-stone text-zinc-200 hover:text-white"
                                            }
                                        }
                                    >
                                        <IconNavGlyph kind=icon class="w-3.5 h-3.5 text-[#ff8000] shrink-0" />
                                        <span class="truncate">{label}</span>
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="pt-2 border-t border-zinc-800 space-y-2">
                        <a
                            href="/recruiter"
                            on:click=move |_| mobile_open.set(false)
                            class="mc-btn-emerald p-2.5 flex items-center justify-between gap-2 text-xs min-w-0"
                        >
                            <div class="flex items-center gap-2 min-w-0">
                                <IconSparkles class="w-4 h-4 text-emerald-200 shrink-0" />
                                <span class="font-pixel text-[10px] truncate">"RECRUITER BRIEFING (30s)"</span>
                            </div>
                            <span class="text-[10px] text-emerald-200 font-mono shrink-0">"FAST TRACK"</span>
                        </a>

                        <a
                            href="/roleforge?tab=defense"
                            on:click=move |_| mobile_open.set(false)
                            class="mc-btn-stone p-2.5 flex items-center justify-between gap-2 text-xs text-yellow-300 min-w-0"
                        >
                            <div class="flex items-center gap-2 min-w-0">
                                <IconShield class="w-4 h-4 text-amber-400 shrink-0" />
                                <span class="font-pixel text-[10px] truncate">"DEFENSE ARENA"</span>
                            </div>
                            <span class="text-[10px] text-zinc-400 font-mono shrink-0">"VERIFY"</span>
                        </a>

                        <a
                            href=SITE_ASSETS.resume_pdf.to_string()
                            download="Asish_Oliver_M_Resume.pdf"
                            on:click=move |_| mobile_open.set(false)
                            class="mc-btn p-2.5 flex items-center justify-between gap-2 text-xs text-sky-200 hover:text-white min-w-0"
                        >
                            <div class="flex items-center gap-2 min-w-0">
                                <IconFileText class="w-4 h-4 text-sky-400 shrink-0" />
                                <span class="font-pixel text-[10px] truncate">"DOWNLOAD RESUME (PDF)"</span>
                            </div>
                            <span class="text-[10px] text-zinc-400 font-mono shrink-0">"PDF"</span>
                        </a>

                        <div class="grid grid-cols-2 gap-2">
                            {mobile_resumes
                                .iter()
                                .map(|resume| {
                                    view! {
                                        <a
                                            href=resume.pdf_href.clone()
                                            download=resume.file_name.clone()
                                            on:click=move |_| mobile_open.set(false)
                                            class="mc-btn-stone p-2 flex items-center justify-center gap-1.5 text-sky-300 hover:text-white min-w-0"
                                        >
                                            <IconFileText class="w-3.5 h-3.5 text-sky-400 shrink-0" />
                                            <span class="font-pixel text-[10px] truncate">{resume.short_label.clone()}</span>
                                        </a>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                </div>
            </Show>
        </nav>
    }
}
