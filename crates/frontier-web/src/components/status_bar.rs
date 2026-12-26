use crate::components::voxel_ui::IconChevronRight;
use leptos::prelude::*;

#[component]
pub fn RedstoneStatusBar(
    #[prop(default = "SYSTEM BOOT: OK".to_string(), into)] status: String,
    #[prop(default = "TRICHY, INDIA [10.7905° N, 78.7047° E]".to_string(), into)] location: String,
    #[prop(default = "ENGINEERING PROOF".to_string(), into)] badge_text: String,
    #[prop(default = "VERIFIED & LIVE".to_string(), into)] badge_label: String,
    #[prop(optional, into)] badge_href: String,
) -> impl IntoView {
    let has_bracket = location.contains('[');
    let (loc_prefix, loc_coords) = if has_bracket {
        let mut parts = location.splitn(2, '[');
        (
            parts.next().unwrap_or_default().trim().to_string(),
            format!("[{}", parts.next().unwrap_or_default()),
        )
    } else {
        (location, String::new())
    };
    let has_badge_text = !badge_text.is_empty();
    let has_href = !badge_href.is_empty();

    view! {
        <div class="bg-[#18181c] border-b-2 border-[#101012] px-4 sm:px-6 py-2 font-mono text-xs text-zinc-300 flex flex-wrap items-center justify-between gap-x-3 gap-y-1 shadow-inner overflow-hidden">
            <div class="flex items-center gap-2.5 min-w-0">
                <span class="w-2.5 h-2.5 bg-emerald-400 border border-emerald-200 shadow-[0_0_6px_#34d399] shrink-0 animate-pulse" aria-hidden="true"></span>
                <span class="font-pixel text-[11px] text-white mc-text-shadow min-w-0 leading-snug sm:truncate">
                    {status}
                </span>
                <span class="hidden sm:inline text-zinc-500 shrink-0" aria-hidden="true">"|"</span>
                <span class="hidden sm:inline min-w-0 text-zinc-200 truncate">
                    {loc_prefix}
                    {has_bracket.then(|| {
                        view! {
                            <span class="hidden md:inline text-zinc-400">{format!(" {loc_coords}")}</span>
                        }
                    })}
                </span>
            </div>

            <div class="shrink-0 flex items-center gap-2 text-xs">
                {if has_href {
                    view! {
                        <a
                            href=badge_href
                            class="hidden sm:flex items-center gap-1.5 text-yellow-400 hover:text-white font-pixel text-[11px] mc-text-shadow transition-colors"
                        >
                            {has_badge_text.then(|| {
                                view! {
                                    <span class="hidden sm:inline text-zinc-300 font-mono text-xs">{badge_text.clone()}</span>
                                }
                            })}
                            <span class="text-yellow-400">{badge_label.clone()}</span>
                            <IconChevronRight class="w-3.5 h-3.5" />
                        </a>
                    }
                    .into_any()
                } else {
                    view! {
                        <>
                            {has_badge_text.then(|| {
                                view! {
                                    <span class="hidden sm:inline text-zinc-300">{badge_text.clone()}</span>
                                }
                            })}
                            <span class="font-pixel text-[11px] text-emerald-400 mc-text-shadow whitespace-nowrap">
                                {badge_label.clone()}
                            </span>
                        </>
                    }
                    .into_any()
                }}
            </div>
        </div>
    }
}
