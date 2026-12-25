use frontier_data::{EDUCATION, EXPERIENCE, FACILITIES, PROFILE_DATA, PROJECTS, SITE_ASSETS};
use leptos::prelude::*;

fn world_to_svg(x: f64, z: f64) -> (f64, f64) {
    let svg_x = ((x + 36.0) / 72.0) * 460.0 + 20.0;
    let svg_y = ((z + 36.0) / 72.0) * 460.0 + 20.0;
    (svg_x, svg_y)
}

#[component]
pub fn WorldFallback() -> impl IntoView {
    let selected_id = RwSignal::new(String::from("telemetry"));
    let profile = &*PROFILE_DATA;
    let email = profile.links.email.as_str();
    let mailto = format!("mailto:{email}");
    let github = profile.links.github.as_str();
    let linkedin = profile.links.linkedin.as_str();
    let resume_pdf = SITE_ASSETS.resume_pdf;

    let selected_facility = Signal::derive(move || {
        let id = selected_id.get();
        FACILITIES
            .iter()
            .find(|f| f.id == id)
            .unwrap_or(&FACILITIES[0])
    });

    view! {
        <div class="min-h-screen bg-[#0c0d12] text-[#f4f4f5] font-mono p-4 sm:p-8 lg:p-12 max-w-7xl mx-auto">
            <div class="border-2 border-[#f59e0b]/40 bg-[#f59e0b]/10 p-3.5 mb-8 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-2 text-xs text-[#f59e0b]">
                <span class="font-bold tracking-wide">
                    "2D ENGINEERING WORLD MAP ACTIVE — WEBGL ACCELERATION OPTIONAL"
                </span>
                <span class="text-[10px] font-semibold bg-[#f59e0b]/20 px-2 py-0.5 border border-[#f59e0b]/30">
                    "ALL 7 FACILITIES OPERATIONAL"
                </span>
            </div>

            <header class="border-b-2 border-[#27272a] pb-8 mb-10 grid grid-cols-1 md:grid-cols-12 gap-6 items-center">
                <div class="md:col-span-8 space-y-3">
                    <div class="text-xs text-[#3b82f6] uppercase tracking-[0.2em] font-bold">
                        "ASISH OLIVER M // ENGINEERING WORLD"
                    </div>
                    <a href="/visit" class="inline-block underline text-cyan-300 text-xs">
                        "Visitor journeys, project depths and architecture exhibits"
                    </a>
                    <h1 class="text-3xl sm:text-4xl font-black tracking-tight text-white">
                        {profile.name.clone()}
                    </h1>
                    <div class="flex flex-wrap gap-2">
                        {profile
                            .roles
                            .iter()
                            .map(|role| {
                                view! {
                                    <span class="text-xs px-3 py-1 bg-[#18181b] border-2 border-[#3f3f46] text-[#e4e4e7] font-bold">
                                        {role.clone()}
                                    </span>
                                }
                            })
                            .collect_view()}
                    </div>
                    <p class="text-sm text-[#a1a1aa] max-w-2xl leading-relaxed">
                        {profile.statement.clone()}
                    </p>
                    <div class="flex flex-wrap items-center gap-2.5 pt-2 border-t border-[#27272a]">
                        <a
                            href={resume_pdf}
                            download="Asish_Oliver_M_Resume.pdf"
                            class="px-3 py-1.5 bg-[#0284c7] hover:bg-[#0369a1] text-white text-xs font-bold border border-[#38bdf8]"
                        >
                            "DOWNLOAD RESUME (PDF)"
                        </a>
                        <a
                            href={github}
                            target="_blank"
                            rel="noopener noreferrer"
                            class="px-3 py-1.5 bg-[#18181b] hover:bg-[#27272a] text-zinc-300 hover:text-white text-xs border border-[#3f3f46]"
                        >
                            "GITHUB"
                        </a>
                        <a
                            href={linkedin}
                            target="_blank"
                            rel="noopener noreferrer"
                            class="px-3 py-1.5 bg-[#18181b] hover:bg-[#27272a] text-zinc-300 hover:text-white text-xs border border-[#3f3f46]"
                        >
                            "LINKEDIN"
                        </a>
                        <a
                            href={mailto.clone()}
                            class="px-3 py-1.5 bg-[#18181b] hover:bg-[#27272a] text-emerald-400 text-xs border border-emerald-800"
                        >
                            "EMAIL"
                        </a>
                        <a
                            href="/"
                            class="px-3 py-1.5 bg-[#292d34] hover:bg-[#3f3f46] text-white text-xs border border-[#7E8790]"
                        >
                            "HOME CONSOLE"
                        </a>
                    </div>
                </div>
                <div class="md:col-span-4 flex flex-col items-center">
                    <div class="w-36 h-48 bg-[#18181b] border-4 border-[#3f3f46] p-2 flex items-center justify-center">
                        <img
                            src="/world/avatar/asish-race-engineer.png"
                            alt={profile.avatar.alt.clone()}
                            width="120"
                            height="160"
                            class="object-contain w-full h-full"
                        />
                    </div>
                    <div class="text-[10px] text-[#f59e0b] font-bold mt-2 tracking-wider">
                        "ASISH OLIVER M // VOXEL AVATAR"
                    </div>
                </div>
            </header>

            <section class="mb-12">
                <div class="flex items-center justify-between mb-4">
                    <h2 class="text-xs sm:text-sm uppercase tracking-widest text-[#71717a] font-bold">
                        "CAMPUS CARTOGRAPHER RADAR // 2D VOXEL WORLD LAYOUT"
                    </h2>
                    <span class="text-[10px] text-[#71717a] hidden sm:inline">
                        "CLICK ANY FACILITY PINPOINT TO INSPECT"
                    </span>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 bg-[#14151b] border-2 border-[#3f3f46] p-4 sm:p-6">
                    <div class="lg:col-span-7 flex flex-col items-center">
                        <div class="relative w-full aspect-square max-w-[500px] bg-[#1a1b23] border-2 border-[#2d2e39] overflow-hidden">
                            <svg viewBox="0 0 500 500" class="w-full h-full select-none" role="img" aria-label="2D Campus Map">
                                <path
                                    d="M 120 180 C 120 100, 360 80, 380 160 C 400 240, 390 340, 320 380 C 240 420, 160 380, 130 320 Z"
                                    fill="none"
                                    stroke="#27272a"
                                    stroke-width="38"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                />
                                <path
                                    d="M 120 180 C 120 100, 360 80, 380 160 C 400 240, 390 340, 320 380 C 240 420, 160 380, 130 320 Z"
                                    fill="none"
                                    stroke="#3f3f46"
                                    stroke-width="32"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                />
                                <path
                                    d="M 140 160 L 140 320"
                                    fill="none"
                                    stroke="#52525b"
                                    stroke-width="12"
                                    stroke-dasharray="4 4"
                                />
                                <rect x="122" y="235" width="36" height="8" fill="#ffffff" stroke="#000000" stroke-width="1" />
                                <text x="140" y="230" fill="#f4f4f5" font-size="8" font-weight="bold" text-anchor="middle">
                                    "START / FINISH"
                                </text>
                                {FACILITIES
                                    .iter()
                                    .map(|fac| {
                                        let id_str = fac.id.clone();
                                        let id_click = fac.id.clone();
                                        let (sx, sy) = world_to_svg(fac.coordinates[0], fac.coordinates[2]);
                                        let accent = fac.color_accent.clone();
                                        let short_label = fac
                                            .name
                                            .split('/')
                                            .next()
                                            .unwrap_or(&fac.name)
                                            .to_string();
                                        view! {
                                            <g
                                                class="cursor-pointer"
                                                on:click=move |_| selected_id.set(id_click.clone())
                                            >
                                                <rect
                                                    x={sx - 12.0}
                                                    y={sy - 12.0}
                                                    width="24"
                                                    height="24"
                                                    fill={move || if selected_id.get() == id_str { accent.clone() } else { "#18181b".to_string() }}
                                                    stroke={fac.color_accent.clone()}
                                                    stroke-width="2"
                                                />
                                                <rect
                                                    x={sx - 4.0}
                                                    y={sy - 4.0}
                                                    width="8"
                                                    height="8"
                                                    fill={fac.color_accent.clone()}
                                                />
                                                <text
                                                    x={sx}
                                                    y={sy + 24.0}
                                                    fill="#e4e4e7"
                                                    font-size="9"
                                                    font-weight="bold"
                                                    text-anchor="middle"
                                                >
                                                    {short_label}
                                                </text>
                                            </g>
                                        }
                                    })
                                    .collect_view()}
                            </svg>
                        </div>

                        <div class="mt-4 flex flex-wrap justify-center gap-1.5 p-2 bg-[#18181b] border-2 border-[#3f3f46]">
                            {FACILITIES
                                .iter()
                                .enumerate()
                                .map(|(idx, fac)| {
                                    let id_cmp = fac.id.clone();
                                    let id_click = fac.id.clone();
                                    let label = fac
                                        .code
                                        .split('/')
                                        .nth(1)
                                        .map(|s| s.trim().to_string())
                                        .unwrap_or_else(|| fac.id.to_uppercase());
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| selected_id.set(id_click.clone())
                                            class=move || {
                                                if selected_id.get() == id_cmp {
                                                    "px-3 py-1.5 text-[11px] font-bold border bg-[#2563eb] text-white border-white"
                                                } else {
                                                    "px-3 py-1.5 text-[11px] font-bold border bg-[#27272a] text-[#a1a1aa] border-[#3f3f46] hover:text-white"
                                                }
                                            }
                                        >
                                            {format!("[{}] {}", idx + 1, label)}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>

                    <div class="lg:col-span-5 flex flex-col justify-between border-t-2 lg:border-t-0 lg:border-l-2 border-[#27272a] pt-4 lg:pt-0 lg:pl-6">
                        {move || {
                            let fac = selected_facility.get();
                            let proj = fac
                                .project_slug
                                .as_deref()
                                .and_then(|slug| PROJECTS.iter().find(|p| p.slug == slug));
                            view! {
                                <div class="space-y-4">
                                    <div class="flex items-center justify-between text-xs">
                                        <span class="font-bold text-[#f59e0b]">{fac.code.clone()}</span>
                                        <span class="text-[11px] text-[#a1a1aa]">
                                            {format!("X: {:.0}, Z: {:.0}", fac.coordinates[0], fac.coordinates[2])}
                                        </span>
                                    </div>
                                    <div>
                                        <h3 class="text-xl font-bold text-white">{fac.name.clone()}</h3>
                                        <p class="text-xs font-semibold text-[#3b82f6] mt-1">{fac.tagline.clone()}</p>
                                    </div>
                                    <p class="text-xs text-[#a1a1aa] leading-relaxed">{fac.description.clone()}</p>
                                    <div class="text-[11px] bg-[#18181b] border border-[#27272a] p-2.5">
                                        <span class="text-[#71717a] block text-[9px] uppercase mb-0.5">"CORE DISCIPLINE"</span>
                                        <span class="text-[#f4f4f5] font-bold">{fac.discipline.clone()}</span>
                                    </div>
                                    <ul class="space-y-1.5">
                                        {fac.features
                                            .iter()
                                            .map(|feat| {
                                                view! {
                                                    <li class="text-xs text-[#d4d4d8]">{format!("> {feat}")}</li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                    {proj.map(|p| {
                                        let href = format!("/work/{}", p.slug);
                                        view! {
                                            <div class="space-y-3 border border-[#27272a] bg-[#0c0d12] p-3.5">
                                                <div class="flex items-center justify-between text-[10px]">
                                                    <span class="uppercase text-[#3b82f6] font-bold">
                                                        {format!("PROJECT: {}", p.short_title)}
                                                    </span>
                                                    <span class="text-[#10b981] font-bold">{format!("{:?}", p.status)}</span>
                                                </div>
                                                <div class="grid grid-cols-2 gap-2 pt-2 border-t border-[#27272a]">
                                                    {p.metrics
                                                        .as_deref()
                                                        .unwrap_or(&[])
                                                        .iter()
                                                        .take(4)
                                                        .map(|m| {
                                                            view! {
                                                                <div>
                                                                    <div class="text-xs font-bold text-white">{m.value.clone()}</div>
                                                                    <div class="text-[9px] text-[#71717a] uppercase">{m.label.clone()}</div>
                                                                </div>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </div>
                                                <a
                                                    href={href}
                                                    class="block w-full text-center px-4 py-2 bg-[#2563eb] hover:bg-[#1d4ed8] text-white text-xs font-bold border-2 border-[#60a5fa]"
                                                >
                                                    "INSPECT SYSTEM CASE STUDY ->"
                                                </a>
                                            </div>
                                        }
                                    })}
                                    {if proj.is_none() {
                                        view! {
                                            <a
                                                href={mailto.clone()}
                                                class="block w-full text-center px-4 py-2 bg-[#059669] hover:bg-[#047857] text-white text-xs font-bold border-2 border-[#34d399]"
                                            >
                                                "CONTACT ENGINEERING HQ"
                                            </a>
                                        }
                                        .into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                </div>
                            }
                        }}
                    </div>
                </div>
            </section>

            <section class="grid grid-cols-1 md:grid-cols-2 gap-8 border-t-2 border-[#27272a] pt-10">
                <div>
                    <h2 class="text-sm uppercase tracking-widest text-[#71717a] mb-4 font-bold">
                        "ENGINEERING TIMELINE WALL"
                    </h2>
                    <div class="space-y-3">
                        {EXPERIENCE
                            .iter()
                            .map(|exp| {
                                view! {
                                    <div class="border-2 border-[#27272a] bg-[#121215] p-4">
                                        <div class="flex justify-between text-xs text-[#3b82f6] font-bold mb-1">
                                            <span>{exp.role.clone()}</span>
                                            <span class="text-[#71717a] text-[10px]">{exp.period.clone()}</span>
                                        </div>
                                        <div class="text-xs text-white font-semibold">{exp.organization.clone()}</div>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
                <div>
                    <h2 class="text-sm uppercase tracking-widest text-[#71717a] mb-4 font-bold">
                        "EDUCATION & HQ"
                    </h2>
                    <div class="border-2 border-[#27272a] bg-[#121215] p-4 mb-4">
                        <div class="text-xs font-bold text-white">{EDUCATION.institution.clone()}</div>
                        <div class="text-xs text-[#a1a1aa] mt-1">{EDUCATION.program.clone()}</div>
                    </div>
                    <div class="border-2 border-[#27272a] bg-[#121215] p-4 flex items-center justify-between gap-2">
                        <span class="text-xs text-white">{email}</span>
                        <a
                            href={format!("mailto:{email}")}
                            class="text-xs px-3 py-1.5 bg-[#2563eb] hover:bg-[#1d4ed8] text-white font-bold border border-[#60a5fa]"
                        >
                            "EMAIL"
                        </a>
                    </div>
                </div>
            </section>
        </div>
    }
}
