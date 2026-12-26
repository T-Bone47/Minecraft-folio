use frontier_data::PROFILE_DATA;
use leptos::prelude::*;

#[component]
pub fn AvatarFallback() -> impl IntoView {
    let profile = &*PROFILE_DATA;
    view! {
        <figure class="border border-zinc-600 bg-zinc-950 p-4 inline-flex flex-col items-center gap-3 text-center max-w-sm">
            <img
                src="/world/avatar/asish-race-engineer.png"
                alt={profile.avatar.alt.clone()}
                width="300"
                height="480"
                class="w-[300px] h-auto object-contain border border-zinc-700 bg-[#171A20]"
            />
            <figcaption class="text-xs font-mono text-zinc-300 leading-relaxed">
                "3D preview unavailable. The portrait shows the same ASISH Race Engineer model."
            </figcaption>
        </figure>
    }
}
