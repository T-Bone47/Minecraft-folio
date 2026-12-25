use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{IconArrowUpRight, IconFileText};
use frontier_data::RECRUITER_SUMMARY;
use leptos::prelude::*;

#[component]
pub fn SummaryPage() -> impl IntoView {
    let summary = &*RECRUITER_SUMMARY;
    let email_href = format!("mailto:{}", summary.contact.email);

    let on_print = move |_| {
        #[cfg(target_arch = "wasm32")]
        crate::pages::trigger_print();
    };

    view! {
        <div class="min-h-screen flex flex-col bg-transparent text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black print:bg-white print:text-zinc-900">
            <div class="print:hidden">
                <PortfolioNav />
                <RedstoneStatusBar
                    status="SUMMARY: 1-PAGE RECRUITER SHEET"
                    location="PRINTABLE & SHAREABLE"
                    badge_text="PDF"
                    badge_label="RECRUITER HUB"
                    badge_href="/recruiter"
                />
            </div>

            <main id="main-content" class="flex-1 max-w-4xl w-full mx-auto px-3 sm:px-6 py-6 sm:py-10 space-y-5 print:max-w-none print:px-0 print:py-0 print:space-y-0">
                <div class="print:hidden mc-gui-box p-4 flex flex-wrap items-center justify-between gap-3">
                    <div class="flex flex-wrap items-center gap-2.5">
                        <a href="/recruiter" class="mc-btn-stone px-3 py-2 text-[10px] font-pixel flex items-center gap-1.5">
                            <span>"< RECRUITER HUB"</span>
                        </a>
                        <button
                            type="button"
                            on:click=on_print
                            class="voxel-btn voxel-btn-gold px-3.5 py-2 text-[10px] font-pixel flex items-center gap-2"
                        >
                            <span>"PRINT / SAVE 1-PAGE PDF"</span>
                        </button>
                        <a
                            href=summary.summary_pdf_href.clone()
                            download=summary.summary_pdf_file_name.clone()
                            class="mc-btn-emerald px-3.5 py-2 text-[10px] font-pixel flex items-center gap-2"
                        >
                            <span>"DOWNLOAD 1-PAGE PDF"</span>
                        </a>
                    </div>

                    <div class="flex flex-wrap items-center gap-3 text-[10px] font-pixel text-zinc-400">
                        <a href="/resume.txt" class="hover:text-white flex items-center gap-1">
                            <IconFileText class="w-3.5 h-3.5 text-sky-400" />
                            <span>"ATS PLAIN TEXT"</span>
                        </a>
                        <a href="/dossier" class="hover:text-white">"2-PAGE DOSSIER"</a>
                    </div>
                </div>

                <article
                    aria-label="Printable one-page recruiter summary"
                    class="bg-white text-zinc-900 border-2 border-zinc-300 shadow-2xl p-4 sm:p-7 space-y-4 font-sans print:border-0 print:shadow-none print:p-0 print:space-y-2.5 print:text-[10px] print:leading-[1.28]"
                >
                    <header class="border-b-2 border-amber-500 pb-2.5 print:pb-1.5 space-y-1">
                        <div class="flex flex-col sm:flex-row sm:items-baseline justify-between gap-1">
                            <h1 class="text-xl sm:text-2xl font-bold tracking-tight text-zinc-950 print:text-lg">
                                {summary.name.clone()}
                            </h1>
                            <span class="text-[11px] font-semibold uppercase tracking-wider text-zinc-600 print:text-[9px]">
                                {format!("{} · {}", summary.contact.location, summary.contact.timezone)}
                            </span>
                        </div>

                        <p class="text-xs sm:text-sm font-bold text-blue-800 print:text-[10px]">
                            {summary.headline.clone()}
                        </p>
                        <p class="text-[11px] italic text-zinc-600 print:text-[9px]">
                            {summary.domain_edge.clone()}
                        </p>

                        <div class="flex flex-wrap items-center gap-x-3 gap-y-1 pt-1 text-[11px] text-zinc-700 print:text-[8.5px]">
                            <span>{summary.contact.phone.clone()}</span>
                            <span aria-hidden="true">"·"</span>
                            <a href=email_href class="text-blue-700 underline break-all">
                                {summary.contact.email.clone()}
                            </a>
                            <span aria-hidden="true">"·"</span>
                            <a href=summary.contact.github.clone() target="_blank" rel="noopener noreferrer" class="text-blue-700 underline break-all">
                                {summary.contact.github.replace("https://", "")}
                            </a>
                            <span aria-hidden="true">"·"</span>
                            <a href=summary.contact.linkedin.clone() target="_blank" rel="noopener noreferrer" class="text-blue-700 underline break-all">
                                {summary.contact.linkedin.replace("https://www.", "")}
                            </a>
                            <span aria-hidden="true">"·"</span>
                            <a href=summary.contact.portfolio.clone() target="_blank" rel="noopener noreferrer" class="text-blue-700 underline break-all">
                                {summary.contact.portfolio.replace("https://", "")}
                            </a>
                        </div>
                    </header>

                    <section class="space-y-1.5 print:space-y-1">
                        <h2 class="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
                            "Availability & Hiring Snapshot"
                        </h2>
                        <dl class="grid grid-cols-1 sm:grid-cols-2 gap-x-4 gap-y-1 text-xs print:grid-cols-2 print:gap-y-0.5 print:text-[9px]">
                            {summary
                                .hiring_snapshot
                                .iter()
                                .map(|item| {
                                    view! {
                                        <div class="min-w-0">
                                            <dt class="font-semibold text-zinc-800 inline">{format!("{}: ", item.label)}</dt>
                                            <dd class="text-zinc-700 inline">{item.value.clone()}</dd>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </dl>
                    </section>

                    <section class="space-y-1.5 print:space-y-1">
                        <h2 class="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
                            "Role Priority (Strongest Evidence First)"
                        </h2>
                        <ol class="space-y-1 text-xs print:space-y-0.5 print:text-[8.8px]">
                            {summary
                                .roles
                                .iter()
                                .enumerate()
                                .map(|(idx, role)| {
                                    view! {
                                        <li class="text-zinc-800">
                                            <strong class="text-zinc-950">
                                                {format!("#{} {} ({}): ", idx + 1, role.label, role.tier.as_str())}
                                            </strong>
                                            <span class="text-zinc-700">{role.note.clone()}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ol>
                    </section>

                    <section class="space-y-2 print:space-y-1">
                        <h2 class="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
                            "Experience & Education"
                        </h2>
                        <div class="space-y-1">
                            <div class="flex flex-wrap items-baseline justify-between gap-1 text-xs print:text-[9.5px]">
                                <div>
                                    <strong class="text-zinc-950">{summary.experience.organization.clone()}</strong>
                                    <span class="italic text-blue-800">{format!(" — {}", summary.experience.role)}</span>
                                </div>
                                <span class="text-[11px] text-zinc-600 print:text-[8.5px]">{summary.experience.period.clone()}</span>
                            </div>
                            <ul class="list-disc pl-4 space-y-0.5 text-xs text-zinc-700 print:text-[8.8px] print:space-y-0">
                                {summary
                                    .experience
                                    .bullets
                                    .iter()
                                    .map(|b| view! { <li>{b.clone()}</li> })
                                    .collect_view()}
                            </ul>
                        </div>

                        <div class="flex flex-wrap items-baseline justify-between gap-1 text-xs pt-0.5 print:text-[9px]">
                            <div>
                                <strong class="text-zinc-950">{summary.education.institution.clone()}</strong>
                                <span class="text-zinc-700">{format!(" — {}", summary.education.program)}</span>
                                <span class="block text-[11px] text-zinc-600 print:text-[8.3px]">{summary.education.leadership.clone()}</span>
                            </div>
                            <span class="text-[11px] text-zinc-600 print:text-[8.5px]">{summary.education.period.clone()}</span>
                        </div>
                    </section>

                    <section class="space-y-1 print:space-y-0.5">
                        <h2 class="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
                            "Technical Skills"
                        </h2>
                        <div class="space-y-0.5 text-xs text-zinc-700 print:text-[8.8px]">
                            {summary
                                .skills
                                .iter()
                                .map(|g| {
                                    view! {
                                        <div>
                                            <strong class="text-zinc-950">{format!("{}: ", g.label)}</strong>
                                            {g.items.clone()}
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </section>

                    <section class="space-y-1.5 print:space-y-1">
                        <h2 class="text-[11px] font-bold uppercase tracking-wider text-zinc-900 border-b border-zinc-300 pb-0.5 print:text-[9.5px]">
                            "Top 3 Projects"
                        </h2>
                        <div class="space-y-1.5 print:space-y-1">
                            {summary
                                .top_projects
                                .iter()
                                .map(|p| {
                                    let repo = p.repository.clone();
                                    view! {
                                        <div class="text-xs print:text-[8.8px]">
                                            <div class="flex flex-wrap items-baseline justify-between gap-x-2">
                                                <div class="font-semibold text-zinc-950">
                                                    <a href=format!("/work/{}", p.slug) class="hover:underline">
                                                        {p.title.clone()}
                                                    </a>
                                                    <span class="font-normal text-zinc-500">{format!(" ({})", p.year)}</span>
                                                    <span class="font-normal text-zinc-700">{format!(" — {}", p.tagline)}</span>
                                                </div>
                                                {repo.map(|url| {
                                                    let label = url.replace("https://", "");
                                                    view! {
                                                        <a href=url target="_blank" rel="noopener noreferrer" class="text-[11px] text-blue-700 underline inline-flex items-center gap-0.5 print:text-[8.2px]">
                                                            <span>{label}</span>
                                                            <IconArrowUpRight class="w-2.5 h-2.5 print:hidden" />
                                                        </a>
                                                    }
                                                })}
                                            </div>
                                            <p class="text-zinc-700">
                                                {p.summary.clone()}
                                                <span class="text-zinc-500">{format!(" [{}]", p.stack.join(", "))}</span>
                                            </p>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </section>

                    <div class="pt-1.5 border-t border-zinc-300 flex flex-wrap items-center justify-between gap-2 text-[10px] text-zinc-600 print:pt-1 print:text-[8px]">
                        <span>
                            "Interactive summary & role-specific resumes: "
                            <a href="/recruiter" class="text-blue-700 underline">
                                {format!("{}/recruiter", summary.contact.portfolio)}
                            </a>
                        </span>
                        <span>{format!("Summary PDF: {}", summary.summary_pdf_file_name)}</span>
                    </div>
                </article>
            </main>

            <div class="print:hidden">
                <PortfolioFooter />
            </div>
        </div>
    }
}
