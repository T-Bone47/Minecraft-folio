use crate::components::voxel_ui::{IconSend, IconTerminal, IconTrash};
use crate::state::AppState;
use frontier_core::cli::{autocomplete_cli, execute_cli_command};
use leptos::html;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

/// Returns `true` when `key` toggles the Quake CLI overlay outside text inputs.
pub fn is_cli_toggle_key(key: &str, is_input_target: bool) -> bool {
    !is_input_target && (key == "`" || key == "~")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabAction {
    PassThrough,
    Complete(String),
    ShowMatches(Vec<&'static str>),
}

/// Pure Tab-autocomplete decision matching `components/cli/TerminalWindow.tsx`.
/// Never blocks `Shift+Tab`, empty input, or zero-match completions.
pub fn decide_cli_tab(input: &str, shift_key: bool) -> TabAction {
    if shift_key {
        return TabAction::PassThrough;
    }
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return TabAction::PassThrough;
    }
    let matches = autocomplete_cli(trimmed);
    match matches.len() {
        0 => TabAction::PassThrough,
        1 => TabAction::Complete(format!("{} ", matches[0])),
        _ => TabAction::ShowMatches(matches),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabTrapDecision {
    Block,
    FocusIndex(usize),
    AllowDefault,
}

/// Computes the next focus target when `Tab` / `Shift+Tab` fires inside the modal dialog.
pub fn decide_focus_trap_tab(
    focusable_count: usize,
    active_index: Option<usize>,
    shift_key: bool,
) -> TabTrapDecision {
    if focusable_count == 0 {
        return TabTrapDecision::Block;
    }
    let last = focusable_count - 1;
    match active_index {
        None => TabTrapDecision::FocusIndex(if shift_key { last } else { 0 }),
        Some(0) if shift_key => TabTrapDecision::FocusIndex(last),
        Some(idx) if !shift_key && idx == last => TabTrapDecision::FocusIndex(0),
        Some(_) => TabTrapDecision::AllowDefault,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineKind {
    Input,
    System,
    Error,
    Output,
}

#[derive(Debug, Clone)]
struct TerminalLine {
    id: u64,
    kind: LineKind,
    content: String,
    timestamp: String,
}

fn current_timestamp() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::new_0()
            .to_locale_time_string("en-US")
            .as_string()
            .unwrap_or_else(|| "00:00:00".to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "00:00:00".to_string()
    }
}

#[cfg(target_arch = "wasm32")]
mod dom_focus {
    use super::{TabTrapDecision, decide_focus_trap_tab};
    use leptos::html;
    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    const FOCUSABLE_SELECTOR: &str = "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex=\"-1\"])";

    pub fn focus_after_frame_button(node_ref: NodeRef<html::Button>) {
        if let Some(win) = web_sys::window() {
            let cb = Closure::once_into_js(move || {
                if let Some(el) = node_ref.try_get_untracked().flatten() {
                    let _ = el.focus();
                }
            });
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    pub fn focus_after_frame_input(node_ref: NodeRef<html::Input>) {
        if let Some(win) = web_sys::window() {
            let cb = Closure::once_into_js(move || {
                if let Some(el) = node_ref.try_get_untracked().flatten() {
                    let _ = el.focus();
                }
            });
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    pub fn is_text_input_target(target: Option<web_sys::EventTarget>) -> bool {
        let Some(el) = target.and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else {
            return false;
        };
        let tag = el.tag_name();
        tag == "INPUT" || tag == "TEXTAREA" || el.is_content_editable()
    }

    pub fn trap_tab_within_dialog(e: &web_sys::KeyboardEvent, dialog: &web_sys::HtmlElement) {
        if e.key() != "Tab" || e.default_prevented() {
            return;
        }
        let Ok(list) = dialog.query_selector_all(FOCUSABLE_SELECTOR) else {
            return;
        };

        let mut focusables: Vec<web_sys::HtmlElement> = Vec::new();
        for i in 0..list.length() {
            if let Some(node) = list.item(i)
                && let Ok(el) = node.dyn_into::<web_sys::HtmlElement>()
            {
                let rect = el.get_bounding_client_rect();
                if rect.width() > 0.0 && rect.height() > 0.0 {
                    focusables.push(el);
                }
            }
        }

        let active_el = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element());
        let active_index = active_el.as_ref().and_then(|active| {
            focusables
                .iter()
                .position(|el| el.is_same_node(Some(active)))
        });

        match decide_focus_trap_tab(focusables.len(), active_index, e.shift_key()) {
            TabTrapDecision::Block => e.prevent_default(),
            TabTrapDecision::FocusIndex(idx) => {
                e.prevent_default();
                if let Some(target) = focusables.get(idx) {
                    let _ = target.focus();
                }
            }
            TabTrapDecision::AllowDefault => {}
        }
    }

    pub fn scroll_to_bottom(bottom_ref: NodeRef<html::Div>) {
        if let Some(el) = bottom_ref.try_get_untracked().flatten() {
            let opts = web_sys::ScrollIntoViewOptions::new();
            opts.set_behavior(web_sys::ScrollBehavior::Smooth);
            el.scroll_into_view_with_scroll_into_view_options(&opts);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod dom_focus {
    use leptos::html;
    use leptos::prelude::*;

    pub fn focus_after_frame_button(_node_ref: NodeRef<html::Button>) {}
}

const QUICK_COMMANDS: [&str; 8] = [
    "help",
    "telemetry",
    "garage",
    "chaos",
    "dossier",
    "whoami",
    "sysinfo",
    "clear",
];

fn initial_lines() -> Vec<TerminalLine> {
    let ts = current_timestamp();
    vec![
        TerminalLine {
            id: 1,
            kind: LineKind::System,
            content:
                "ASISH: THE ENGINEERING FRONTIER — QUAKE CLI v2.4 [CONNECTED TO CANONICAL RUNTIME]"
                    .to_string(),
            timestamp: ts.clone(),
        },
        TerminalLine {
            id: 2,
            kind: LineKind::System,
            content: "Type 'help' to inspect commands. Try 'telemetry', 'garage', 'chaos', or 'dossier'. Press Tab for autocomplete.".to_string(),
            timestamp: ts,
        },
    ]
}

#[component]
pub fn TerminalWindow(
    #[prop(optional, into)] initial_command: String,
    #[prop(optional)] is_overlay: bool,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional)] on_navigate: Option<Callback<String>>,
) -> impl IntoView {
    let lines = RwSignal::new(initial_lines());
    let next_id = RwSignal::new(3_u64);
    let input_val = RwSignal::new(initial_command);
    let history = RwSignal::new(Vec::<String>::new());
    let history_idx = RwSignal::new(-1_i32);
    let bottom_ref = NodeRef::<html::Div>::new();
    let input_ref = NodeRef::<html::Input>::new();

    #[cfg(target_arch = "wasm32")]
    {
        Effect::new(move |_| {
            let _len = lines.get().len();
            dom_focus::scroll_to_bottom(bottom_ref);
        });

        if is_overlay {
            Effect::new(move |_| {
                dom_focus::focus_after_frame_input(input_ref);
            });
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (bottom_ref, input_ref, is_overlay);

    let run_command = move |raw: String| {
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        history.update(|h| {
            h.insert(0, trimmed.clone());
            if h.len() > 50 {
                h.truncate(50);
            }
        });
        history_idx.set(-1);

        let id_in = next_id.get_untracked();
        next_id.set(id_in + 1);
        lines.update(|buf| {
            buf.push(TerminalLine {
                id: id_in,
                kind: LineKind::Input,
                content: trimmed.clone(),
                timestamp: current_timestamp(),
            });
        });
        input_val.set(String::new());

        let result = execute_cli_command(&trimmed);
        if let Some(action) = result.system_action {
            match action.action_type.as_str() {
                "clear" => {
                    lines.set(Vec::new());
                    return;
                }
                "navigate" => {
                    if let Some(dest) = action.payload {
                        if let Some(cb) = on_navigate {
                            cb.run(dest);
                        }
                        if is_overlay && let Some(close_cb) = on_close {
                            close_cb.run(());
                            return;
                        }
                    }
                }
                _ => {}
            }
        }

        let id_out = next_id.get_untracked();
        next_id.set(id_out + 1);
        let kind = if result.status == "error" {
            LineKind::Error
        } else {
            LineKind::Output
        };
        lines.update(|buf| {
            buf.push(TerminalLine {
                id: id_out,
                kind,
                content: result.output,
                timestamp: current_timestamp(),
            });
        });
    };

    let on_keydown = move |e: web_sys::KeyboardEvent| {
        match e.key().as_str() {
            "Enter" => {
                e.prevent_default();
                run_command(input_val.get_untracked());
            }
            "ArrowUp" => {
                e.prevent_default();
                let h = history.get_untracked();
                let next = history_idx.get_untracked() + 1;
                if (next as usize) < h.len() {
                    history_idx.set(next);
                    input_val.set(h[next as usize].clone());
                }
            }
            "ArrowDown" => {
                e.prevent_default();
                let curr = history_idx.get_untracked();
                if curr > 0 {
                    let next = curr - 1;
                    history_idx.set(next);
                    let h = history.get_untracked();
                    input_val.set(h.get(next as usize).cloned().unwrap_or_default());
                } else if curr == 0 {
                    history_idx.set(-1);
                    input_val.set(String::new());
                }
            }
            "Tab" => {
                // Shift+Tab is always left free; empty or zero-match Tab advances focus.
                match decide_cli_tab(&input_val.get_untracked(), e.shift_key()) {
                    TabAction::PassThrough => {}
                    TabAction::Complete(completed) => {
                        e.prevent_default();
                        input_val.set(completed);
                    }
                    TabAction::ShowMatches(matches) => {
                        e.prevent_default();
                        let id_tab = next_id.get_untracked();
                        next_id.set(id_tab + 1);
                        lines.update(|buf| {
                            buf.push(TerminalLine {
                                id: id_tab,
                                kind: LineKind::System,
                                content: format!("Possible matches: {}", matches.join(", ")),
                                timestamp: current_timestamp(),
                            });
                        });
                    }
                }
            }
            "Escape" => {
                if let Some(close_cb) = on_close {
                    e.prevent_default();
                    e.stop_propagation();
                    close_cb.run(());
                }
            }
            _ => {}
        }
    };

    view! {
        <div class="w-full h-full flex flex-col mc-panel-dark !bg-[#0b0e14] border-2 border-[#7E8790] font-mono text-xs shadow-2xl relative overflow-hidden select-text text-[#E8EBED]">
            <div class="flex items-center justify-between gap-2 px-3 sm:px-4 py-2.5 bg-[#1a1e26] border-b border-[#343b48] shrink-0">
                <div class="flex items-center gap-2 min-w-0">
                    <IconTerminal class="w-4 h-4 text-[#64C99B] shrink-0" />
                    <span class="font-pixel text-[10px] text-[#E8EBED] tracking-wider truncate">
                        "ASISH@FRONTIER: ~ "
                        <span class="hidden sm:inline text-[#9ca3af]">"(UNIX & VOXEL SHELL)"</span>
                    </span>
                    <span class="text-[9px] px-2 py-0.5 bg-[#10251c] text-[#64C99B] border border-[#64C99B]/40 hidden md:inline shrink-0">
                        "60Hz RK4 ONLINE"
                    </span>
                </div>

                <div class="flex items-center gap-2 shrink-0">
                    <button
                        type="button"
                        on:click=move |_| lines.set(Vec::new())
                        class="px-2 py-1 bg-[#242934] hover:bg-[#2f3644] text-[#C8CDD2] hover:text-white border border-[#475060] transition-colors flex items-center gap-1 text-[10px]"
                        title="Clear Terminal Output"
                        aria-label="Clear Terminal Output"
                    >
                        <IconTrash class="w-3.5 h-3.5" />
                        <span class="hidden sm:inline font-pixel text-[8px]">"CLEAR"</span>
                    </button>
                    {on_close.map(|close_cb| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| close_cb.run(())
                                class="px-2.5 py-1 font-pixel text-[9px] bg-[#A51125] hover:bg-[#D71D35] text-white border border-[#f4b1ba]/40 transition-colors"
                                title="Close Terminal (ESC or `)"
                            >
                                "ESC / CLOSE"
                            </button>
                        }
                    })}
                </div>
            </div>

            <div class="px-3 sm:px-4 py-2 bg-[#12161d] border-b border-[#292d34] flex items-center gap-1.5 overflow-x-auto shrink-0">
                <span class="text-[9px] font-pixel text-[#8d96a2] uppercase tracking-widest shrink-0 mr-1">
                    "COMMANDS:"
                </span>
                {QUICK_COMMANDS
                    .iter()
                    .map(|cmd| {
                        let cmd_str = (*cmd).to_string();
                        view! {
                            <button
                                type="button"
                                on:click=move |_| run_command(cmd_str.clone())
                                class="px-2 py-1 bg-[#1b2029] hover:bg-[#132920] text-[#E8EBED] hover:text-[#64C99B] border border-[#343b48] hover:border-[#64C99B]/60 font-mono text-[11px] shrink-0 transition-colors"
                            >
                                <span class="text-[#64C99B] mr-0.5">"$"</span>
                                {*cmd}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div
                role="log"
                aria-live="polite"
                aria-label="Command output"
                class="flex-1 p-3 sm:p-4 overflow-y-auto space-y-3 bg-[#0b0e14] font-mono leading-relaxed text-[#E8EBED]"
            >
                <For each=move || lines.get() key=|line| line.id let:line>
                    <div class="space-y-1">
                        {match line.kind {
                            LineKind::Input => view! {
                                <div class="flex items-center gap-2 text-[#E9B958]">
                                    <span class="text-[#64C99B] font-pixel text-[9px] shrink-0">"asish@frontier:~$"</span>
                                    <span class="font-semibold text-[#F4F3EF] break-all">{line.content}</span>
                                    <span class="text-[9px] text-zinc-500 ml-auto shrink-0">{line.timestamp}</span>
                                </div>
                            }
                            .into_any(),
                            LineKind::System => view! {
                                <div class="text-[#C8CDD2] text-xs border-l-2 border-[#64C99B] bg-[#131821] px-3 py-2">
                                    {line.content}
                                </div>
                            }
                            .into_any(),
                            LineKind::Error => view! {
                                <div class="text-rose-200 bg-rose-950/50 border border-rose-500/50 p-2.5 whitespace-pre-wrap font-mono text-xs overflow-x-auto">
                                    {line.content}
                                </div>
                            }
                            .into_any(),
                            LineKind::Output => view! {
                                <div class="text-[#d6f5e5] whitespace-pre-wrap font-mono text-[11px] bg-[#11161f] p-3 border-l-2 border-[#64C99B]/60 overflow-x-auto">
                                    {line.content}
                                </div>
                            }
                            .into_any(),
                        }}
                    </div>
                </For>
                <div node_ref=bottom_ref></div>
            </div>

            <div class="p-2.5 sm:p-3 bg-[#141820] border-t border-[#2c323d] shrink-0">
                <div class="cli-prompt-bar flex items-center gap-2 bg-[#090c11] border border-[#3a404d] px-2.5 sm:px-3 py-1.5 transition-colors">
                    <span class="text-[#64C99B] font-pixel text-[10px] shrink-0">
                        <span class="hidden min-[420px]:inline">"asish@frontier:"</span>
                        "~$"
                    </span>
                    <input
                        node_ref=input_ref
                        type="text"
                        prop:value=move || input_val.get()
                        on:input=move |e| input_val.set(event_target_value(&e))
                        on:keydown=on_keydown
                        aria-label="Engineering shell command input"
                        placeholder="Type command... (e.g. telemetry, garage, chaos, dossier, help)"
                        class="cli-prompt-input flex-1 min-w-0 bg-transparent border-none outline-none text-[#F4F3EF] font-mono text-xs caret-[#64C99B] placeholder:text-zinc-500"
                    />
                    <button
                        type="button"
                        on:click=move |_| run_command(input_val.get_untracked())
                        disabled=move || input_val.get().trim().is_empty()
                        aria-label="Run command"
                        class="px-2.5 py-1.5 bg-[#15803d] hover:bg-[#16a34a] text-white border border-[#64C99B]/60 text-xs font-mono flex items-center gap-1 transition-colors disabled:bg-[#1f242d] disabled:border-[#343b48] disabled:text-zinc-500 disabled:cursor-not-allowed shrink-0"
                    >
                        <IconSend class="w-3.5 h-3.5" />
                    </button>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn GlobalQuakeTerminal() -> impl IntoView {
    let is_open = use_context::<AppState>()
        .map(|s| s.cli_open)
        .unwrap_or_else(|| RwSignal::new(false));
    let trigger_ref = NodeRef::<html::Button>::new();
    let dialog_ref = NodeRef::<html::Div>::new();
    let navigate = use_navigate();

    let close_overlay = Callback::new(move |()| {
        is_open.set(false);
        dom_focus::focus_after_frame_button(trigger_ref);
    });

    let handle_navigate = Callback::new(move |dest: String| {
        navigate(&dest, Default::default());
    });

    #[cfg(target_arch = "wasm32")]
    {
        let _global_key = window_event_listener(leptos::ev::keydown, move |e| {
            let key = e.key();
            let is_input = dom_focus::is_text_input_target(e.target());
            let open_now = is_open.try_get_untracked().unwrap_or(false);
            if is_cli_toggle_key(&key, is_input) {
                e.prevent_default();
                if open_now {
                    close_overlay.run(());
                } else {
                    is_open.set(true);
                }
            } else if key == "Escape" && open_now {
                close_overlay.run(());
            }
        });

        let _trap_key = window_event_listener(leptos::ev::keydown, move |e| {
            if !is_open.try_get_untracked().unwrap_or(false) {
                return;
            }
            if let Some(dialog) = dialog_ref.try_get_untracked().flatten() {
                dom_focus::trap_tab_within_dialog(&e, &dialog);
            }
        });
    }

    view! {
        <>
            <div class="fixed bottom-4 right-4 z-50 print:hidden">
                <button
                    id="cli-trigger-btn"
                    node_ref=trigger_ref
                    type="button"
                    on:click=move |_| {
                        if is_open.get_untracked() {
                            close_overlay.run(());
                        } else {
                            is_open.set(true);
                        }
                    }
                    class="px-3 py-1.5 flex items-center justify-center gap-2 font-pixel text-[10px] bg-[#171A20]/95 border-2 border-[#64C99B]/80 text-[#E8EBED] shadow-[0_4px_12px_rgba(0,0,0,0.85)] hover:bg-[#132920] hover:text-[#64C99B] transition-all hover:scale-105 active:scale-95"
                    title="Toggle Quake Engineering Shell (` or ~)"
                    aria-label=move || {
                        if is_open.get() {
                            "Close command shell"
                        } else {
                            "Open command shell"
                        }
                    }
                    aria-expanded=move || if is_open.get() { "true" } else { "false" }
                >
                    <IconTerminal class="w-3.5 h-3.5 text-[#64C99B]" />
                    <span class="hidden sm:inline">
                        {move || if is_open.get() { "CLOSE SHELL [~]" } else { "CLI SHELL [~]" }}
                    </span>
                </button>
            </div>

            <Show when=move || is_open.get()>
                <div
                    node_ref=dialog_ref
                    role="dialog"
                    aria-modal="true"
                    aria-label="Quake Engineering Shell"
                    class="fixed inset-0 z-50 flex flex-col justify-start print:hidden"
                >
                    <div
                        class="fixed inset-0 bg-black/75 backdrop-blur-sm transition-opacity"
                        on:click=move |_| close_overlay.run(())
                    ></div>
                    <div class="relative z-10 w-full h-[70vh] sm:h-[65vh] max-w-5xl mx-auto shadow-2xl p-2 sm:p-4">
                        <TerminalWindow
                            is_overlay=true
                            on_close=close_overlay
                            on_navigate=handle_navigate
                        />
                    </div>
                </div>
            </Show>
        </>
    }
}

/// Renders an open CLI dialog markup snapshot for host accessibility contract tests.
pub fn render_open_dialog_contract_html() -> String {
    Owner::new().with(|| {
        let close_cb = Callback::new(|()| {});
        view! {
            <div role="dialog" aria-modal="true" aria-label="Quake Engineering Shell">
                <TerminalWindow is_overlay=false on_close=close_cb />
            </div>
        }
        .to_html()
    })
}
