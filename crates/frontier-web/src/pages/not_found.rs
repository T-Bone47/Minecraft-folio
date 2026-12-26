use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use frontier_data::SITE_IDENTITY_DATA;
use leptos::prelude::*;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    let email_href = format!("mailto:{}", SITE_IDENTITY_DATA.social.email);

    view! {
        <div class="min-h-screen flex flex-col bg-transparent text-[#f4f4f5]">
            <PortfolioNav />
            <main
                id="main-content"
                class="flex-1 flex items-center justify-center px-4 py-16"
            >
                <div class="mc-gui-box max-w-2xl w-full p-8 sm:p-12 text-center space-y-6">
                    <div class="font-pixel text-[10px] uppercase tracking-widest text-[#ff8000]">
                        "Signal 404 // Lookup Failed"
                    </div>
                    <h1 class="font-pixel text-2xl sm:text-4xl text-white mc-text-shadow leading-tight">
                        "SYSTEM NOT FOUND"
                    </h1>
                    <p class="text-sm font-mono text-zinc-300 leading-relaxed">
                        "The requested engineering system could not be located. The block coordinates in the request do not correspond to anything built in this world."
                    </p>
                    <div class="mc-slot-box p-4 font-mono text-[11px] text-zinc-400 text-left space-y-1.5">
                        <div>"> RESOLVING ROUTE..."</div>
                        <div class="text-red-400">"> ERROR: no matching facility"</div>
                        <div>"> FALLBACK: engineering world index"</div>
                    </div>
                    <div class="flex flex-col sm:flex-row items-center justify-center gap-3 pt-2">
                        <a href="/world" class="mc-btn-gold px-5 py-3 text-xs">
                            "RETURN TO WORLD"
                        </a>
                        <a href="/work" class="mc-btn-stone px-4 py-3 text-xs">
                            "ENGINEERING INDEX"
                        </a>
                        <a href=email_href class="mc-btn-emerald px-4 py-3 text-xs">
                            "EMAIL ASISH"
                        </a>
                    </div>
                </div>
            </main>
            <PortfolioFooter />
        </div>
    }
}
