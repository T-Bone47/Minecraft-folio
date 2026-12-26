use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelModal, VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::download_text_file;
use frontier_core::forge::{
    ExecutionTrace, ForgeBlueprint, ForgeEdge, ForgeNode, GraphValidationResult,
    execute_forge_pipeline, forge_blocks, parse_blueprint, preset_blueprints, serialize_blueprint,
    validate_forge_blueprint,
};
use leptos::prelude::*;
use std::collections::BTreeMap;

/// Parse and strictly validate an imported Forge blueprint JSON payload.
/// Rejects oversized payloads, malformed JSON, unknown block types, port mismatches, and cycles.
pub fn parse_and_validate_blueprint_json(
    json_str: &str,
) -> Result<(ForgeBlueprint, GraphValidationResult), String> {
    let bp = parse_blueprint(json_str)?;
    let validation = validate_forge_blueprint(&bp);
    if !validation.valid {
        let codes = validation
            .issues
            .iter()
            .filter(|i| i.severity == "error")
            .map(|i| format!("{}: {}", i.code, i.message))
            .collect::<Vec<_>>()
            .join(" | ");
        return Err(codes);
    }
    Ok((bp, validation))
}

fn initial_blueprint() -> ForgeBlueprint {
    preset_blueprints()
        .values()
        .next()
        .cloned()
        .unwrap_or_else(|| ForgeBlueprint {
            id: "empty".to_string(),
            name: "Empty Blueprint".to_string(),
            description: String::new(),
            recommended_role: None,
            nodes: Vec::new(),
            edges: Vec::new(),
        })
}

fn category_color(category: &str) -> &'static str {
    match category {
        "source" => "#22d3ee",
        "validator" => "#f59e0b",
        "dedup" | "transform" => "#a78bfa",
        "storage" => "#34d399",
        "monitor" => "#fb7185",
        _ => "#94a3b8",
    }
}

#[component]
pub fn ForgePage() -> impl IntoView {
    let init_bp = initial_blueprint();
    let init_json = serialize_blueprint(&init_bp).unwrap_or_default();

    let blueprint = RwSignal::new(init_bp);
    let next_node_seq = RwSignal::new(100_u32);
    let next_edge_seq = RwSignal::new(100_u32);
    let selected_node_id = RwSignal::new(None::<String>);
    let edge_src_node = RwSignal::new(String::new());
    let edge_tgt_node = RwSignal::new(String::new());
    let import_json = RwSignal::new(init_json);
    let import_feedback = RwSignal::new(None::<(bool, String)>);
    let last_trace = RwSignal::new(None::<ExecutionTrace>);
    let debrief_open = RwSignal::new(false);

    let validation = Memo::new(move |_| validate_forge_blueprint(&blueprint.get()));

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="FORGE: READY"
                location="DIRECTED GRAPH ARCHITECTURE LAB"
                badge_text="DAG VALIDATOR"
                badge_label="BROWSER SIM"
                badge_href="/sourcecore"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Emerald>"WORKBENCH // SYSTEMS FORGE"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Amber>"DETERMINISTIC BROWSER SIMULATION"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "SYSTEMS FORGE"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-emerald-400">
                        "Assemble directed acyclic telemetry pipelines, validate port compatibility and cycle safety in real time, and run deterministic browser simulations against synthetic frames (never fabricating external CI metrics)."
                    </p>
                </header>

                <section class="space-y-2.5">
                    <h2 class="sr-only">"Preset Blueprints"</h2>
                    <div class="flex flex-wrap items-center gap-2">
                        {preset_blueprints()
                            .values()
                            .map(|preset| {
                                let p = preset.clone();
                                let label = preset.name.clone();
                                view! {
                                    <button
                                        type="button"
                                        data-preset-id=preset.id.clone()
                                        on:click=move |_| {
                                            let serialized = serialize_blueprint(&p).unwrap_or_default();
                                            let _ = blueprint.try_set(p.clone());
                                            let _ = import_json.try_set(serialized);
                                            let _ = import_feedback.try_set(None);
                                        }
                                        class="voxel-btn px-3 py-1.5 text-[10px] font-pixel text-cyan-300 hover:text-white"
                                    >
                                        {label}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <div class="pt-2.5 border-t border-[#2d333d] flex flex-wrap items-center justify-between gap-2">
                        <span class="font-mono text-[11px] text-zinc-400">
                            "Run deterministic frame trace against the current DAG."
                        </span>
                        <button
                            type="button"
                            data-testid="forge-run-btn"
                            disabled=move || !validation.get().valid
                            on:click=move |_| {
                                let bp = blueprint.get();
                                let trace = execute_forge_pipeline(&bp, None);
                                let _ = last_trace.try_set(Some(trace));
                                let _ = debrief_open.try_set(true);
                            }
                            class="voxel-btn voxel-btn-emerald px-4 py-2 text-[10px] font-pixel disabled:opacity-40 disabled:cursor-not-allowed shrink-0"
                        >
                            "RUN SIMULATION & DEBRIEF"
                        </button>
                    </div>
                </section>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                    <VoxelPanel
                        material=VoxelPanelMaterial::Deepslate
                        title="BLOCK PALETTE & EDGES"
                        title_lamp=VoxelLampTone::Cyan
                        class="lg:col-span-4 min-w-0"
                    >
                        <div class="space-y-4 font-mono text-xs">
                            <div class="space-y-2">
                                <h2 class="font-pixel text-[10px] text-amber-300 uppercase">"Add Pipeline Block"</h2>
                                <div class="grid grid-cols-1 gap-1.5">
                                    {forge_blocks()
                                        .values()
                                        .map(|blk| {
                                            let btype = blk.block_type.clone();
                                            let bname = blk.name.clone();
                                            let bcat = blk.category.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    data-add-block=blk.block_type.clone()
                                                    on:click=move |_| {
                                                        let seq = next_node_seq.get_untracked();
                                                        let _ = next_node_seq.try_set(seq + 1);
                                                        let idx = blueprint.get_untracked().nodes.len();
                                                        let new_node = ForgeNode {
                                                            id: format!("node-{seq}"),
                                                            block_type: btype.clone(),
                                                            x: 60.0 + ((idx % 4) as f64) * 140.0,
                                                            y: 60.0 + ((idx / 4) as f64) * 90.0,
                                                            config: BTreeMap::new(),
                                                        };
                                                        let _ = blueprint.try_update(|bp| bp.nodes.push(new_node));
                                                        if let Ok(s) = serialize_blueprint(&blueprint.get_untracked()) {
                                                            let _ = import_json.try_set(s);
                                                        }
                                                    }
                                                    class="flex items-center justify-between gap-2 px-2.5 py-2 border border-[#3f4756] bg-[#121418] hover:border-amber-400 text-left"
                                                >
                                                    <span class="text-zinc-100 truncate">{bname}</span>
                                                    <span class="text-[9px] uppercase text-cyan-300 shrink-0">{bcat}</span>
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            </div>

                            <div class="space-y-2 border-t border-[#2d333d] pt-3">
                                <h3 class="font-pixel text-[10px] text-cyan-300 uppercase">"Connect Edge"</h3>
                                {move || {
                                    let nodes = blueprint.get().nodes;
                                    view! {
                                        <div class="space-y-2">
                                            <select
                                                class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                                                aria-label="Source node"
                                                prop:value=move || edge_src_node.get()
                                                on:change=move |ev| { let _ = edge_src_node.try_set(event_target_value(&ev)); }
                                            >
                                                <option value="">"Source node..."</option>
                                                {nodes.iter().map(|n| view! {
                                                    <option value=n.id.clone()>{format!("{} ({})", n.id, n.block_type)}</option>
                                                }).collect_view()}
                                            </select>
                                            <select
                                                class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                                                aria-label="Target node"
                                                prop:value=move || edge_tgt_node.get()
                                                on:change=move |ev| { let _ = edge_tgt_node.try_set(event_target_value(&ev)); }
                                            >
                                                <option value="">"Target node..."</option>
                                                {nodes.iter().map(|n| view! {
                                                    <option value=n.id.clone()>{format!("{} ({})", n.id, n.block_type)}</option>
                                                }).collect_view()}
                                            </select>
                                            <button
                                                type="button"
                                                data-testid="forge-connect-edge-btn"
                                                on:click=move |_| {
                                                    let src_id = edge_src_node.get_untracked();
                                                    let tgt_id = edge_tgt_node.get_untracked();
                                                    if src_id.is_empty() || tgt_id.is_empty() {
                                                        return;
                                                    }
                                                    let bp_snap = blueprint.get_untracked();
                                                    let blocks = forge_blocks();
                                                    let src_port = bp_snap.nodes.iter().find(|n| n.id == src_id)
                                                        .and_then(|n| blocks.get(&n.block_type))
                                                        .and_then(|b| b.output_ports.first())
                                                        .map(|p| p.id.clone())
                                                        .unwrap_or_else(|| "out".to_string());
                                                    let tgt_port = bp_snap.nodes.iter().find(|n| n.id == tgt_id)
                                                        .and_then(|n| blocks.get(&n.block_type))
                                                        .and_then(|b| b.input_ports.first())
                                                        .map(|p| p.id.clone())
                                                        .unwrap_or_else(|| "in".to_string());
                                                    let seq = next_edge_seq.get_untracked();
                                                    let _ = next_edge_seq.try_set(seq + 1);
                                                    let _ = blueprint.try_update(|bp| {
                                                        bp.edges.push(ForgeEdge {
                                                            id: format!("edge-{seq}"),
                                                            source_node_id: src_id,
                                                            source_port_id: src_port,
                                                            target_node_id: tgt_id,
                                                            target_port_id: tgt_port,
                                                        });
                                                    });
                                                    if let Ok(s) = serialize_blueprint(&blueprint.get_untracked()) {
                                                        let _ = import_json.try_set(s);
                                                    }
                                                }
                                                class="voxel-btn w-full py-1.5 text-[10px] font-pixel text-amber-300"
                                            >
                                                "ADD EDGE"
                                            </button>
                                        </div>
                                    }
                                }}
                            </div>
                        </div>
                    </VoxelPanel>

                    <div class="lg:col-span-8 space-y-5 min-w-0">
                        <VoxelPanel
                            material=VoxelPanelMaterial::Carbon
                            title="DIRECTED GRAPH CANVAS & VALIDATOR"
                            title_lamp=VoxelLampTone::Emerald
                        >
                            {move || {
                                let bp = blueprint.get();
                                let val = validation.get();
                                let blocks = forge_blocks();
                                let pos_map: BTreeMap<String, (f64, f64)> = bp
                                    .nodes
                                    .iter()
                                    .enumerate()
                                    .map(|(i, n)| {
                                        let x = 20.0 + ((i % 4) as f64) * 184.0;
                                        let y = 26.0 + ((i / 4) as f64) * 92.0;
                                        (n.id.clone(), (x, y))
                                    })
                                    .collect();
                                let rows = (bp.nodes.len().div_ceil(4)).max(1);
                                let svg_h = (rows * 92 + 52).max(210);
                                let sel_id = selected_node_id.get();

                                view! {
                                    <div class="space-y-4">
                                        <div class="flex flex-wrap items-center justify-between gap-2">
                                            <h2 class="font-pixel text-[11px] text-white uppercase">{bp.name.clone()}</h2>
                                            <span
                                                data-testid="forge-validation-badge"
                                                class=if val.valid {
                                                    "px-2 py-1 border border-emerald-500/60 bg-emerald-950/50 text-emerald-300 font-pixel text-[9px]"
                                                } else {
                                                    "px-2 py-1 border border-red-500/60 bg-red-950/50 text-red-300 font-pixel text-[9px]"
                                                }
                                            >
                                                {if val.valid { "DAG VALID" } else { "INVALID GRAPH" }}
                                            </span>
                                        </div>

                                        <div class="bg-[#0e1015] border border-[#2d333d] p-2">
                                            <svg viewBox=format!("0 0 760 {svg_h}") class="w-full h-auto max-w-full block" role="img" aria-label="Systems Forge directed graph">
                                                <defs>
                                                    <marker id="forge-arrow" markerWidth="8" markerHeight="6" refX="8" refY="3" orient="auto">
                                                        <polygon points="0 0, 8 3, 0 6" fill="#22d3ee" />
                                                    </marker>
                                                </defs>
                                                {bp.edges.iter().map(|e| {
                                                    let p1 = pos_map.get(&e.source_node_id).copied().unwrap_or((20.0, 26.0));
                                                    let p2 = pos_map.get(&e.target_node_id).copied().unwrap_or((204.0, 26.0));
                                                    let sx = p1.0 + 156.0;
                                                    let sy = p1.1 + 28.0;
                                                    let tx = p2.0 - 2.0;
                                                    let ty = p2.1 + 28.0;
                                                    let d = if (p2.1 - p1.1).abs() < 1.0 && p2.0 > p1.0 + 156.0 {
                                                        format!("M {sx:.1} {sy:.1} H {tx:.1}")
                                                    } else {
                                                        let stub_x = (sx + 12.0).min(752.0);
                                                        let gap_y = if p2.1 > p1.1 { p1.1 + 74.0 } else { (p1.1 - 16.0).max(8.0) };
                                                        let entry_x = (p2.0 - 12.0).max(8.0);
                                                        format!(
                                                            "M {sx:.1} {sy:.1} H {stub_x:.1} V {gap_y:.1} H {entry_x:.1} V {ty:.1} H {tx:.1}"
                                                        )
                                                    };
                                                    view! {
                                                        <path
                                                            d={d}
                                                            fill="none"
                                                            stroke="#22d3ee"
                                                            stroke-width="2"
                                                            stroke-linejoin="miter"
                                                            marker-end="url(#forge-arrow)"
                                                        />
                                                    }
                                                }).collect_view()}
                                                {bp.nodes.iter().map(|n| {
                                                    let pos = pos_map.get(&n.id).copied().unwrap_or((20.0, 26.0));
                                                    let bdef = blocks.get(&n.block_type);
                                                    let cat = bdef.map(|b| b.category.as_str()).unwrap_or("other");
                                                    let stroke = if sel_id.as_deref() == Some(n.id.as_str()) {
                                                        "#fbbf24"
                                                    } else {
                                                        category_color(cat)
                                                    };
                                                    let nid = n.id.clone();
                                                    let raw_name = bdef.map(|b| b.name.as_str()).unwrap_or(&n.block_type);
                                                    let (line1, line2): (String, String) = if raw_name.chars().count() <= 22 {
                                                        (raw_name.to_string(), String::new())
                                                    } else {
                                                        let mut l1 = String::new();
                                                        let mut l2 = String::new();
                                                        for word in raw_name.split_whitespace() {
                                                            let next_len = if l1.is_empty() { word.len() } else { l1.len() + 1 + word.len() };
                                                            if l2.is_empty() && next_len <= 22 {
                                                                if !l1.is_empty() { l1.push(' '); }
                                                                l1.push_str(word);
                                                            } else {
                                                                if !l2.is_empty() { l2.push(' '); }
                                                                l2.push_str(word);
                                                            }
                                                        }
                                                        (l1, l2.chars().take(24).collect())
                                                    };
                                                    view! {
                                                        <g
                                                            class="cursor-pointer"
                                                            on:click=move |_| { let _ = selected_node_id.try_set(Some(nid.clone())); }
                                                        >
                                                            <rect x={format!("{:.1}", pos.0)} y={format!("{:.1}", pos.1)} width="156" height="56" fill="#181c24" stroke={stroke} stroke-width="2" />
                                                            <text x={format!("{:.1}", pos.0 + 7.0)} y={format!("{:.1}", pos.1 + 17.0)} fill="#f8fafc" font-size="9.5" font-family="monospace">{line1}</text>
                                                            {(!line2.is_empty()).then(|| view! {
                                                                <text x={format!("{:.1}", pos.0 + 7.0)} y={format!("{:.1}", pos.1 + 30.0)} fill="#e2e8f0" font-size="9.5" font-family="monospace">{line2}</text>
                                                            })}
                                                            <text x={format!("{:.1}", pos.0 + 7.0)} y={format!("{:.1}", pos.1 + 46.0)} fill="#94a3b8" font-size="8" font-family="monospace">{n.id.clone()}</text>
                                                        </g>
                                                    }
                                                }).collect_view()}
                                            </svg>
                                        </div>

                                        <div class="space-y-2">
                                            <h3 class="font-pixel text-[10px] text-amber-300 uppercase">"Nodes & Validation Issues"</h3>
                                            <div class="overflow-x-auto max-w-full">
                                                <table class="w-full min-w-[460px] text-left font-mono text-xs border-collapse">
                                                    <thead>
                                                        <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                                            <th class="py-1.5 pr-3">"Node ID"</th>
                                                            <th class="py-1.5 pr-3">"Block Type"</th>
                                                            <th class="py-1.5">"Action"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {bp.nodes.iter().map(|n| {
                                                            let rm_id = n.id.clone();
                                                            view! {
                                                                <tr class="border-b border-[#222730]">
                                                                    <td class="py-1.5 pr-3 text-cyan-300">{n.id.clone()}</td>
                                                                    <td class="py-1.5 pr-3 text-zinc-200">{n.block_type.clone()}</td>
                                                                    <td class="py-1.5">
                                                                        <button
                                                                            type="button"
                                                                            on:click=move |_| {
                                                                                let _ = blueprint.try_update(|b| {
                                                                                    b.nodes.retain(|x| x.id != rm_id);
                                                                                    b.edges.retain(|e| e.source_node_id != rm_id && e.target_node_id != rm_id);
                                                                                });
                                                                                if let Ok(s) = serialize_blueprint(&blueprint.get_untracked()) {
                                                                                    let _ = import_json.try_set(s);
                                                                                }
                                                                            }
                                                                            class="text-[10px] text-red-400 hover:text-red-200 underline"
                                                                        >
                                                                            "Remove"
                                                                        </button>
                                                                    </td>
                                                                </tr>
                                                            }
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>

                                            {(!val.issues.is_empty()).then(|| view! {
                                                <ul class="space-y-1 font-mono text-[11px]" data-testid="forge-issues-list">
                                                    {val.issues.into_iter().map(|iss| {
                                                        let cls = if iss.severity == "error" {
                                                            "p-2 border border-red-500/60 bg-red-950/30 text-red-200"
                                                        } else {
                                                            "p-2 border border-amber-500/60 bg-amber-950/20 text-amber-200"
                                                        };
                                                        view! { <li class=cls>{format!("[{}] {}", iss.code, iss.message)}</li> }
                                                    }).collect_view()}
                                                </ul>
                                            })}
                                        </div>
                                    </div>
                                }
                            }}
                        </VoxelPanel>

                        <VoxelPanel
                            material=VoxelPanelMaterial::Deepslate
                            title="JSON BLUEPRINT IMPORT / EXPORT"
                            title_lamp=VoxelLampTone::Cyan
                        >
                            <div class="space-y-3 font-mono text-xs">
                                <h2 class="font-pixel text-[10px] text-white uppercase">"Strict Allowlist & Size-Bounded JSON"</h2>
                                <textarea
                                    rows="6"
                                    aria-label="Blueprint JSON payload"
                                    class="w-full bg-[#0b0d12] border border-[#3f4756] p-2.5 text-zinc-200 font-mono text-[11px]"
                                    prop:value=move || import_json.get()
                                    on:input=move |ev| { let _ = import_json.try_set(event_target_value(&ev)); }
                                ></textarea>
                                <div class="flex flex-wrap gap-2">
                                    <button
                                        type="button"
                                        data-testid="forge-import-btn"
                                        on:click=move |_| {
                                            let raw = import_json.get_untracked();
                                            match parse_and_validate_blueprint_json(&raw) {
                                                Ok((bp, _)) => {
                                                    let _ = blueprint.try_set(bp);
                                                    let _ = import_feedback.try_set(Some((true, "Blueprint validated and loaded.".to_string())));
                                                }
                                                Err(msg) => {
                                                    let _ = import_feedback.try_set(Some((false, msg)));
                                                }
                                            }
                                        }
                                        class="voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel"
                                    >
                                        "IMPORT & VALIDATE JSON"
                                    </button>
                                    <button
                                        type="button"
                                        on:click=move |_| {
                                            if let Ok(json_str) = serialize_blueprint(&blueprint.get_untracked()) {
                                                let _ = import_json.try_set(json_str.clone());
                                                download_text_file("forge-blueprint.json", "application/json", &json_str);
                                            }
                                        }
                                        class="voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                                    >
                                        "EXPORT JSON"
                                    </button>
                                </div>
                                {move || import_feedback.get().map(|(ok, msg)| {
                                    let cls = if ok {
                                        "p-2 border border-emerald-500/60 bg-emerald-950/30 text-emerald-300"
                                    } else {
                                        "p-2 border border-red-500/60 bg-red-950/30 text-red-300"
                                    };
                                    view! { <div class=cls>{msg}</div> }
                                })}
                            </div>
                        </VoxelPanel>
                    </div>
                </div>

                <VoxelModal is_open=debrief_open title="Systems Forge Execution Debrief" max_width="max-w-3xl">
                    {move || last_trace.get().map(|tr| view! {
                        <div class="space-y-4 font-mono text-xs">
                            <div class="p-3 bg-[#101216] border border-[#2d333d] text-zinc-200">{tr.debrief_summary}</div>
                            <div class="grid grid-cols-2 sm:grid-cols-4 gap-2">
                                <div class="p-2 bg-[#121418] border border-[#2d333d]">
                                    <div class="text-[9px] text-zinc-400">"PROCESSED"</div>
                                    <div class="text-emerald-300 font-bold">{tr.total_events_processed}</div>
                                </div>
                                <div class="p-2 bg-[#121418] border border-[#2d333d]">
                                    <div class="text-[9px] text-zinc-400">"CORRUPT CAUGHT"</div>
                                    <div class="text-amber-300 font-bold">{tr.corrupted_events_handled}</div>
                                </div>
                                <div class="p-2 bg-[#121418] border border-[#2d333d]">
                                    <div class="text-[9px] text-zinc-400">"DUPS CAUGHT"</div>
                                    <div class="text-cyan-300 font-bold">{tr.duplicate_events_detected}</div>
                                </div>
                                <div class="p-2 bg-[#121418] border border-[#2d333d]">
                                    <div class="text-[9px] text-zinc-400">"P50 / P99"</div>
                                    <div class="text-white font-bold">{format!("{:.2}/{:.2}ms", tr.p50_latency_ms, tr.p99_latency_ms)}</div>
                                </div>
                            </div>
                            <div class="space-y-1.5">
                                {tr.invariants.into_iter().map(|inv| view! {
                                    <div class=if inv.passed {
                                        "p-2 border border-emerald-500/40 bg-emerald-950/20 text-emerald-200"
                                    } else {
                                        "p-2 border border-red-500/40 bg-red-950/20 text-red-200"
                                    }>
                                        {format!("[{}] {} — {}", if inv.passed { "PASS" } else { "FAIL" }, inv.name, inv.message)}
                                    </div>
                                }).collect_view()}
                            </div>
                            <div class="overflow-x-auto max-w-full">
                                <table class="w-full min-w-[480px] text-left text-[11px] border-collapse">
                                    <thead>
                                        <tr class="border-b border-[#3f4756] text-zinc-400">
                                            <th class="py-1 pr-2">"#"</th>
                                            <th class="py-1 pr-2">"Stage"</th>
                                            <th class="py-1 pr-2">"Status"</th>
                                            <th class="py-1">"Message"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {tr.step_logs.into_iter().take(18).map(|log| view! {
                                            <tr class="border-b border-[#222730]">
                                                <td class="py-1 pr-2 text-zinc-500">{log.step}</td>
                                                <td class="py-1 pr-2 text-cyan-300">{log.node_name}</td>
                                                <td class="py-1 pr-2 text-amber-300">{log.status}</td>
                                                <td class="py-1 text-zinc-300">{log.message}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    })}
                </VoxelModal>
            </main>
            <PortfolioFooter />
        </div>
    }
}
