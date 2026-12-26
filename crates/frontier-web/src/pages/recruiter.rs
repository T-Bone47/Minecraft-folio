use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    IconArrowUpRight, IconBox, IconChevronRight, IconFileText, IconMail, IconNavGlyph,
    IconSparkles, IconTerminal,
};
use frontier_data::{
    EDUCATION, HIRING_FACTS, PROJECTS, ROLE_PRIORITY, SITE_COUNTS, SITE_IDENTITY_DATA,
    START_HERE_PATH, order_role_resumes, resolve_role_resume_id,
};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

#[component]
pub fn RecruiterPage() -> impl IntoView {
    let query = use_query_map();
    let identity = &*SITE_IDENTITY_DATA;
    let education = &*EDUCATION;
    let email_href = format!("mailto:{}", identity.social.email);
    let top_projects: Vec<_> = PROJECTS.iter().take(3).collect();

    let focused_role_id = Memo::new(move |_| {
        let q = query.get();
        resolve_role_resume_id(q.get("role").as_deref())
    });

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black">
            <PortfolioNav />
            <RedstoneStatusBar
                status="PROFILE: AUTHOR-VERIFIED"
                location="ESTIMATED READING: 30 TO 60 SECONDS"
                badge_text="WORLD"
                badge_label="EXPLORE 3D WORLD"
                badge_href="/world"
            />

            <main id="main-content" class="flex-1 max-w-4xl w-full mx-auto px-4 sm:px-6 py-10 sm:py-16 space-y-10">
                <header class="mc-gui-box p-6 sm:p-8 space-y-4 font-mono !border-emerald-500 shadow-[0_0_24px_rgba(16,185,129,0.25)]">
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#121214] pb-3">
                        <div class="inline-flex items-center gap-2 px-3 py-1 bg-emerald-950 border border-emerald-500 text-emerald-300 font-pixel text-[9px] uppercase mc-text-shadow">
                            <IconSparkles class="w-3.5 h-3.5 text-emerald-400" />
                            <span>"30-SECOND EXECUTIVE DOSSIER"</span>
                        </div>
                        <span class="font-pixel text-[9px] text-emerald-400 mc-text-shadow hidden sm:inline">
                            "TIER: RECRUITER FAST TRACK"
                        </span>
                    </div>

                    <div class="flex flex-col sm:flex-row sm:items-baseline justify-between gap-2">
                        <h1 class="font-pixel text-[15px] min-[360px]:text-xl sm:text-4xl text-white mc-text-shadow uppercase tracking-wide">
                            {identity.name.replace("OLIVER M", "OLIVER\u{00A0}M")}
                        </h1>
                        <span class="font-pixel text-[10px] text-[#00d2be] mc-text-shadow uppercase">
                            "TRICHY, TAMIL NADU, INDIA"
                        </span>
                    </div>

                    <div class="font-pixel text-xs text-yellow-400 mc-text-shadow uppercase">
                        "AI / ML ENGINEER · SOFTWARE ENGINEER · FULL STACK DEVELOPER"
                    </div>

                    <div class="font-pixel text-[9px] text-zinc-400 mc-text-shadow uppercase">
                        "MOTORSPORT SOFTWARE — DOMAIN EDGE · GAME DEVELOPMENT — EXPLORATORY"
                    </div>

                    <p class="text-xs sm:text-sm text-zinc-300 leading-relaxed max-w-3xl pt-1">
                        {format!(
                            "{} The first application is AI/ML, then software engineering, then full-stack work. Motorsport telemetry and simulation are the domain edge.",
                            identity.supporting_statement
                        )}
                    </p>

                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 pt-2 text-[11px]">
                        <div class="mc-slot-box p-2.5">
                            <span class="text-zinc-500 block text-[9px] font-pixel uppercase">"STATUS"</span>
                            <strong class="font-pixel text-xs text-emerald-400 mc-text-shadow">"AVAILABLE"</strong>
                        </div>
                        <div class="mc-slot-box p-2.5">
                            <span class="text-zinc-500 block text-[9px] font-pixel uppercase">"EDUCATION"</span>
                            <strong class="font-pixel text-xs text-white mc-text-shadow">"M.Tech '29"</strong>
                        </div>
                        <div class="mc-slot-box p-2.5">
                            <span class="text-zinc-500 block text-[9px] font-pixel uppercase">"FOCUS"</span>
                            <strong class="font-pixel text-xs text-yellow-400 mc-text-shadow">"AI / ML"</strong>
                        </div>
                        <div class="mc-slot-box p-2.5">
                            <span class="text-zinc-500 block text-[9px] font-pixel uppercase">"FLAGSHIP"</span>
                            <strong class="font-pixel text-xs text-sky-400 mc-text-shadow">"1.06M+ Evts"</strong>
                        </div>
                    </div>

                    <div class="flex flex-wrap items-center gap-3 pt-3 border-t border-[#121214]">
                        <a href="/summary" class="voxel-btn voxel-btn-gold px-4 py-2 text-xs font-pixel flex items-center gap-2 shadow-[0_0_16px_rgba(234,179,8,0.35)]">
                            <IconFileText class="w-4 h-4 text-white" />
                            <span>"1-PAGE PRINTABLE SUMMARY"</span>
                        </a>
                        <a href="/dossier" class="mc-btn-stone px-4 py-2 text-xs font-pixel flex items-center gap-2">
                            <IconFileText class="w-4 h-4 text-yellow-400" />
                            <span>"2-PAGE COMMITTEE DOSSIER"</span>
                        </a>
                        {move || {
                            let focused = focused_role_id.get();
                            order_role_resumes(focused)
                                .into_iter()
                                .map(|resume| {
                                    let is_focused = focused == Some(resume.id);
                                    let cls = if is_focused {
                                        "mc-btn-gold px-4 py-2 text-xs font-pixel flex items-center gap-2 text-white shadow-[0_0_14px_rgba(255,128,0,0.4)]"
                                    } else {
                                        "mc-btn-cyan px-4 py-2 text-xs font-pixel flex items-center gap-2 text-white"
                                    };
                                    let label = if is_focused {
                                        format!("PRIMARY: {} (PDF)", resume.short_label)
                                    } else {
                                        format!("{} (PDF)", resume.short_label)
                                    };
                                    view! {
                                        <a href=resume.pdf_href download=resume.file_name class=cls>
                                            <IconFileText class="w-4 h-4 text-sky-100" />
                                            <span>{label}</span>
                                        </a>
                                    }
                                })
                                .collect_view()
                        }}
                        <a href=email_href.clone() class="mc-btn-emerald px-4 py-2 text-xs font-pixel flex items-center gap-2 max-w-full">
                            <IconMail class="w-3.5 h-3.5 text-emerald-200" />
                            <span class="hidden sm:inline">{format!("CONTACT: {}", identity.social.email)}</span>
                            <span class="sm:hidden">"EMAIL ASISH"</span>
                        </a>
                        <a href=identity.social.github.clone() target="_blank" rel="noopener noreferrer" class="mc-btn-stone px-3 py-2 text-[10px] font-pixel flex items-center gap-1.5">
                            <IconNavGlyph kind="github" class="w-3.5 h-3.5" />
                            <span>"GITHUB"</span>
                        </a>
                        <a href=identity.social.linkedin.clone() target="_blank" rel="noopener noreferrer" class="mc-btn-stone px-3 py-2 text-[10px] font-pixel flex items-center gap-1.5">
                            <IconNavGlyph kind="linkedin" class="w-3.5 h-3.5 text-sky-400" />
                            <span>"LINKEDIN"</span>
                        </a>
                    </div>
                </header>

                // Start Here Path
                <section class="mc-gui-box p-5 sm:p-6 space-y-3 font-mono">
                    <div class="flex flex-wrap items-center justify-between border-b-2 border-[#121214] pb-2 gap-2">
                        <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                            "START HERE"
                        </h2>
                        <span class="font-pixel text-[9px] text-zinc-500 mc-text-shadow">"PICK YOUR TIME BUDGET"</span>
                    </div>

                    <ol class="space-y-2 text-[11px]">
                        {START_HERE_PATH
                            .iter()
                            .map(|step| {
                                view! {
                                    <li class="mc-slot-box p-2.5 space-y-1.5">
                                        <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1">
                                            <span class="font-pixel text-[10px] text-yellow-400 mc-text-shadow uppercase">{step.budget.clone()}</span>
                                            <span class="font-pixel text-[10px] text-white mc-text-shadow uppercase">{step.title.clone()}</span>
                                        </div>
                                        <p class="text-zinc-400 leading-relaxed">{step.body.clone()}</p>
                                        <div class="flex flex-wrap gap-1.5">
                                            {step
                                                .links
                                                .iter()
                                                .map(|link| {
                                                    view! {
                                                        <a
                                                            href=link.href.clone()
                                                            class="mc-btn-stone px-2.5 py-1 text-[9px] font-pixel text-zinc-200 flex items-center gap-1 hover:text-white"
                                                        >
                                                            <span>{link.label.clone()}</span>
                                                            <IconChevronRight class="w-3 h-3" />
                                                        </a>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ol>
                </section>

                // Hiring Logistics
                <section class="mc-gui-box p-5 sm:p-6 space-y-3 font-mono">
                    <div class="flex flex-wrap items-center justify-between border-b-2 border-[#121214] pb-2 gap-2">
                        <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                            "HIRING LOGISTICS"
                        </h2>
                        <a href="/resume.txt" class="font-pixel text-[9px] text-sky-300 hover:text-white mc-text-shadow flex items-center gap-1">
                            <IconFileText class="w-3 h-3" />
                            <span>"PLAIN-TEXT RESUME (ATS)"</span>
                        </a>
                    </div>

                    <div class="grid grid-cols-2 sm:grid-cols-3 gap-2 text-[11px]">
                        {HIRING_FACTS
                            .iter()
                            .map(|fact| {
                                view! {
                                    <div class="mc-slot-box p-2.5">
                                        <span class="text-zinc-500 block text-[9px] font-pixel uppercase">{fact.label.clone()}</span>
                                        <strong class="font-pixel text-[10px] text-emerald-300 mc-text-shadow">{fact.value.clone()}</strong>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                // Role Priority
                <section class="mc-gui-box p-5 sm:p-6 space-y-3 font-mono">
                    <div class="flex items-center justify-between border-b-2 border-[#121214] pb-2 gap-2">
                        <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                            "ROLE PRIORITY"
                        </h2>
                        <span class="font-pixel text-[9px] text-zinc-500 mc-text-shadow">"FIRST CHOICE FIRST"</span>
                    </div>

                    <ol class="space-y-2 text-[11px]">
                        {ROLE_PRIORITY
                            .iter()
                            .enumerate()
                            .map(|(idx, role)| {
                                view! {
                                    <li class="mc-slot-box p-2.5 flex items-start gap-2 sm:gap-3">
                                        <span class="font-pixel text-[10px] text-[#ff8000] mc-text-shadow shrink-0 pt-0.5">
                                            {format!("#{}", idx + 1)}
                                        </span>
                                        <div class="space-y-0.5">
                                            <div class="font-pixel text-[10px] text-white mc-text-shadow uppercase flex flex-wrap items-center gap-1.5">
                                                <span>{role.label.clone()}</span>
                                                <span class="text-[8px] text-emerald-300 border border-emerald-800 px-1 py-0.5">
                                                    {role.tier.as_str()}
                                                </span>
                                            </div>
                                            <p class="text-zinc-400 leading-relaxed">{role.note.clone()}</p>
                                        </div>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ol>
                </section>

                // Role-Targeted Resumes (Query-Param Ordered)
                <section id="role-resumes" class="space-y-4 font-mono">
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-[#121214] pb-2">
                        <h2 class="font-pixel text-xs sm:text-sm uppercase tracking-wider text-white mc-text-shadow">
                            "ROLE-TARGETED RESUMES"
                        </h2>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <a
                                href="/recruiter#role-resumes"
                                class=move || if focused_role_id.get().is_none() { "mc-btn-gold px-2.5 py-1 text-[8px] font-pixel" } else { "mc-btn-stone px-2.5 py-1 text-[8px] font-pixel text-zinc-300" }
                            >
                                "ALL ROLES"
                            </a>
                            <a
                                href="/recruiter?role=ai-ml#role-resumes"
                                class=move || if focused_role_id.get().map(|r| r.as_str()) == Some("ai-ml") { "mc-btn-gold px-2.5 py-1 text-[8px] font-pixel" } else { "mc-btn-stone px-2.5 py-1 text-[8px] font-pixel text-zinc-300" }
                            >
                                "AI/ML FOCUS"
                            </a>
                            <a
                                href="/recruiter?role=software-engineering#role-resumes"
                                class=move || if focused_role_id.get().map(|r| r.as_str()) == Some("software-engineering") { "mc-btn-gold px-2.5 py-1 text-[8px] font-pixel" } else { "mc-btn-stone px-2.5 py-1 text-[8px] font-pixel text-zinc-300" }
                            >
                                "SWE FOCUS"
                            </a>
                        </div>
                    </div>

                    <p class="text-[11px] text-zinc-400 leading-relaxed max-w-3xl">
                        {move || {
                            let focused = focused_role_id.get();
                            match focused {
                                Some(id) => {
                                    let ordered = order_role_resumes(Some(id));
                                    let first = &ordered[0];
                                    format!("Prioritizing {} for {}. Switch tabs above or download the plain-text ATS mirror below.", first.short_label, first.role_target)
                                }
                                None => "Each version is written for one role family. Download the one that matches your opening, or take the plain-text copy for an ATS.".to_string(),
                            }
                        }}
                    </p>

                    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        {move || {
                            let focused = focused_role_id.get();
                            order_role_resumes(focused)
                                .into_iter()
                                .map(|resume| {
                                    let is_focused = focused == Some(resume.id);
                                    let card_cls = if is_focused {
                                        "mc-gui-box p-5 flex flex-col justify-between gap-3 !border-[#ff8000] shadow-[0_0_20px_rgba(255,128,0,0.25)] transition-colors"
                                    } else {
                                        "mc-gui-box p-5 flex flex-col justify-between gap-3 hover:border-[#ff8000] transition-colors"
                                    };
                                    let status_cls = if is_focused {
                                        "font-pixel text-[8px] text-amber-300 uppercase"
                                    } else {
                                        "font-pixel text-[8px] text-zinc-500 uppercase"
                                    };
                                    let status_lbl = if is_focused {
                                        "SELECTED LINK FOCUS"
                                    } else {
                                        "PDF + ATS TEXT"
                                    };
                                    let id_attr = resume.id.as_str().to_string();
                                    view! {
                                        <article data-role-resume=id_attr class=card_cls>
                                            <div class="space-y-3">
                                                <div class="flex items-center justify-between gap-2">
                                                    <span class="inline-flex items-center gap-1.5 px-2 py-0.5 bg-sky-950 border border-sky-600 text-sky-300 font-pixel text-[8px] uppercase">
                                                        {resume.short_label.clone()}
                                                    </span>
                                                    <span class=status_cls>{status_lbl}</span>
                                                </div>

                                                <h3 class="font-pixel text-[10px] text-white mc-text-shadow leading-relaxed uppercase">
                                                    {resume.headline}
                                                </h3>

                                                <p class="text-[11px] text-zinc-300 leading-relaxed">{resume.summary}</p>

                                                <div class="grid grid-cols-2 gap-2 text-[10px]">
                                                    <div class="mc-slot-box p-2">
                                                        <span class="text-zinc-500 block text-[8px] font-pixel uppercase">"BEST FOR"</span>
                                                        <strong class="font-pixel text-[9px] text-emerald-300 mc-text-shadow">{resume.role_target}</strong>
                                                    </div>
                                                    <div class="mc-slot-box p-2">
                                                        <span class="text-zinc-500 block text-[8px] font-pixel uppercase">"MEASURED PROOF"</span>
                                                        <strong class="font-pixel text-[9px] text-yellow-400 mc-text-shadow">{resume.proof}</strong>
                                                    </div>
                                                </div>
                                            </div>

                                            <div class="flex flex-wrap items-center gap-2 pt-3 border-t border-[#121214]">
                                                <a href=resume.pdf_href download=resume.file_name class="mc-btn-gold px-3 py-1.5 text-[10px] font-pixel flex items-center gap-1.5">
                                                    <IconFileText class="w-3.5 h-3.5" />
                                                    <span>"DOWNLOAD PDF"</span>
                                                </a>
                                                <a href=resume.text_href class="mc-btn-stone px-3 py-1.5 text-[9px] font-pixel flex items-center gap-1.5 text-zinc-200">
                                                    <IconTerminal class="w-3 h-3" />
                                                    <span>"ATS PLAIN TEXT"</span>
                                                </a>
                                            </div>
                                        </article>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>
                </section>

                // Top 3 Flagship Engineering Systems
                <section class="space-y-4 font-mono">
                    <div class="flex items-center justify-between border-b-2 border-[#121214] pb-2">
                        <h2 class="font-pixel text-xs sm:text-sm uppercase tracking-wider text-white mc-text-shadow">
                            "TOP 3 CANONICAL ENGINEERING SYSTEMS"
                        </h2>
                        <a href="/work" class="font-pixel text-[9px] text-yellow-400 hover:text-white mc-text-shadow flex items-center gap-1">
                            <span>{format!("ALL {} SYSTEMS", SITE_COUNTS.systems)}</span>
                            <IconChevronRight class="w-3 h-3" />
                        </a>
                    </div>

                    <div class="space-y-4">
                        {top_projects
                            .into_iter()
                            .enumerate()
                            .map(|(idx, p)| {
                                let metrics = p.metrics.clone().unwrap_or_default();
                                let detail_href = format!("/work/{}", p.slug);
                                view! {
                                    <div class="mc-gui-box p-5 space-y-3 hover:border-[#ff8000] transition-colors">
                                        <div class="flex flex-wrap items-center justify-between gap-2">
                                            <div class="flex items-center gap-2">
                                                <span class="font-pixel text-[9px] text-[#ff8000] mc-text-shadow">{format!("#0{}", idx + 1)}</span>
                                                <h3 class="font-pixel text-sm text-white mc-text-shadow">{p.title.clone()}</h3>
                                            </div>
                                            <span class="font-pixel text-[9px] text-emerald-400 mc-text-shadow">{p.facility.to_uppercase()}</span>
                                        </div>

                                        <div class="font-pixel text-[10px] text-[#00d2be] mc-text-shadow">{p.tagline.clone()}</div>
                                        <p class="text-xs text-zinc-300 leading-relaxed">{p.description.clone()}</p>

                                        {(!metrics.is_empty()).then(|| {
                                            view! {
                                                <div class="grid grid-cols-2 sm:grid-cols-3 gap-2 text-[10px]">
                                                    {metrics
                                                        .into_iter()
                                                        .take(3)
                                                        .map(|m| {
                                                            view! {
                                                                <div class="mc-slot-box p-2">
                                                                    <span class="text-zinc-500 block text-[8px] font-pixel uppercase">{m.label}</span>
                                                                    <strong class="font-pixel text-[10px] text-yellow-400 mc-text-shadow">{m.value}</strong>
                                                                </div>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </div>
                                            }
                                        })}

                                        <div class="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-zinc-800 text-[10px]">
                                            <div class="flex flex-wrap gap-1">
                                                {p
                                                    .technologies
                                                    .iter()
                                                    .take(4)
                                                    .map(|t| {
                                                        view! {
                                                            <span class="mc-item-chip px-1.5 py-0.5 text-[9px] text-zinc-300">{t.clone()}</span>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                            <a href=detail_href class="mc-btn-gold px-2.5 py-1 text-[9px] flex items-center gap-1">
                                                <span>"CASE STUDY"</span>
                                                <IconChevronRight class="w-3 h-3" />
                                            </a>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                // Technical Proficiency Inventory
                <section class="mc-gui-box p-6 space-y-4 font-mono">
                    <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase border-b-2 border-[#121214] pb-2">
                        "TECHNICAL PROFICIENCY INVENTORY"
                    </h2>
                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-4 text-xs">
                        <div class="mc-slot-box p-3 space-y-2">
                            <span class="font-pixel text-[9px] text-yellow-400 mc-text-shadow uppercase block">"CORE LANGUAGES"</span>
                            <div class="space-y-1 text-zinc-300">
                                <div>"• Python 3.12 (NumPy, Pandas)"</div>
                                <div>"• TypeScript / JavaScript"</div>
                                <div>"• MATLAB (ODE Solvers)"</div>
                                <div>"• C# (Unity 6 / Simulations)"</div>
                                <div>"• SQL (TimescaleDB / PostgreSQL)"</div>
                            </div>
                        </div>
                        <div class="mc-slot-box p-3 space-y-2">
                            <span class="font-pixel text-[9px] text-[#00d2be] mc-text-shadow uppercase block">"SYSTEMS & DATA"</span>
                            <div class="space-y-1 text-zinc-300">
                                <div>"• FastAPI & WebSockets"</div>
                                <div>"• UDP Telemetry Ingestion"</div>
                                <div>"• TimescaleDB Hyper-tables"</div>
                                <div>"• Docker Containerization"</div>
                                <div>"• Next.js & Three.js"</div>
                            </div>
                        </div>
                        <div class="mc-slot-box p-3 space-y-2">
                            <span class="font-pixel text-[9px] text-emerald-400 mc-text-shadow uppercase block">"MOTORSPORT & AI"</span>
                            <div class="space-y-1 text-zinc-300">
                                <div>"• Quasi-Steady Lap Simulation"</div>
                                <div>"• Tyre Thermal & Degradation Models"</div>
                                <div>"• Scikit-learn & XGBoost"</div>
                                <div>"• Vosk Offline STT Audio"</div>
                                <div>"• Pit Window Delta Solvers"</div>
                            </div>
                        </div>
                    </div>
                </section>

                // Academic Accreditation
                <section class="mc-gui-box p-6 space-y-3 font-mono">
                    <div class="flex items-center justify-between border-b-2 border-[#121214] pb-2">
                        <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                            "ACADEMIC ACCREDITATION"
                        </h2>
                        <span class="mc-btn-stone px-2 py-0.5 text-[8px] text-sky-300">"EXPECTED 2029"</span>
                    </div>
                    <div class="mc-slot-box p-3 space-y-1">
                        <h3 class="font-pixel text-xs text-white mc-text-shadow">{education.program.clone()}</h3>
                        <div class="text-xs text-sky-400">{education.institution.clone()}</div>
                        <p class="text-xs text-zinc-300 pt-1 leading-relaxed">
                            "Integrated masters degree program. Core focus on distributed systems, real-time concurrency, numerical methods, and machine learning architectures. (No grades or marks cited; evaluated on demonstrable project deliverables)."
                        </p>
                    </div>
                </section>

                // Direct Action CTA
                <div class="mc-sign p-6 sm:p-8 space-y-4 shadow-[0_6px_0_#000000]">
                    <div class="font-pixel text-[10px] text-yellow-300 mc-text-shadow-gold uppercase tracking-wider">
                        "DIRECT HIRING COMMUNICATION"
                    </div>
                    <div class="text-base text-white font-pixel leading-relaxed mc-text-shadow">
                        "Ready to discuss engineering roles or schedule a technical discussion?"
                    </div>
                    <p class="text-xs sm:text-sm text-[#f5eedc] font-mono leading-relaxed">
                        "I respond within 24 hours. Open to AI/ML and software engineering internships, with full-stack delivery close behind. Motorsport software is my domain edge."
                    </p>
                    <div class="flex flex-wrap items-center gap-3 pt-2">
                        <a href=email_href class="mc-btn-emerald px-4 py-2.5 text-xs flex items-center gap-2 max-w-full">
                            <IconMail class="w-4 h-4" />
                            <span class="hidden sm:inline">{format!("SEND EMAIL: {}", identity.social.email)}</span>
                            <span class="sm:hidden">"SEND EMAIL"</span>
                        </a>
                        <a href=identity.social.linkedin.clone() target="_blank" rel="noopener noreferrer" class="mc-btn-stone px-4 py-2.5 text-xs flex items-center gap-2 text-cyan-200 !border-cyan-700">
                            <IconNavGlyph kind="linkedin" class="w-4 h-4 text-cyan-400" />
                            <span>"CONNECT ON LINKEDIN"</span>
                            <IconArrowUpRight class="w-3.5 h-3.5" />
                        </a>
                        <a href="/world" class="mc-btn-gold px-4 py-2.5 text-xs flex items-center gap-2">
                            <IconBox class="w-4 h-4" />
                            <span>"INSPECT IN 3D WORLD"</span>
                        </a>
                    </div>
                </div>
            </main>

            <PortfolioFooter />
        </div>
    }
}
