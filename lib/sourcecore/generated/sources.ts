/**
 * GENERATED FILE — do not edit by hand.
 * Produced by scripts/sourcecore/build-capsules.mjs from the audited snapshots in
 * lib/sourcecore/capsules/. Every digest below was verified against
 * lib/sourcecore/pinnedDigests.json during generation.
 */

export interface PackagedSource {
  capsuleId: string;
  repoPath: string;
  moduleName: string;
  digest: string;
  source: string;
}

export const PACKAGED_SOURCES: readonly PackagedSource[] = [
  {
    capsuleId: "racemind-undercut",
    repoPath: "backend/strategy/undercut.py",
    moduleName: "racemind_undercut",
    digest: "da418ddf5dad3a1dcb7d7aac6d477f3c305cd9675b2c23d4e46d79bd29317b34",
    source: "\"\"\"Undercut: pit before a rival to gain track position on fresher tyres.\n\nSimplified model - both cars pay roughly the same pit-lane time loss\neventually, so it mostly cancels out of the comparison. What decides an\nundercut is whether the fresh-tyre pace advantage, accumulated over the\nlaps before the rival also pits, is bigger than the gap you're\ncurrently behind by.\n\"\"\"\n\nfrom __future__ import annotations\n\nfrom dataclasses import dataclass\n\n\n@dataclass(frozen=True)\nclass UndercutInput:\n    gap_to_rival_s: float  # positive = rival is ahead by this many seconds\n    fresh_tyre_advantage_s_per_lap: float  # expected pace gain on new tyres vs rival's current tyres\n    assumed_laps_until_rival_pits: int\n\n\n@dataclass(frozen=True)\nclass UndercutAnalysis:\n    is_viable: bool\n    projected_gain_s: float\n    margin_s: float  # positive = comfortably viable, negative = falls short\n\n\ndef analyze(data: UndercutInput) -> UndercutAnalysis:\n    projected_gain = data.fresh_tyre_advantage_s_per_lap * max(data.assumed_laps_until_rival_pits, 0)\n    margin = projected_gain - data.gap_to_rival_s\n    return UndercutAnalysis(\n        is_viable=margin > 0,\n        projected_gain_s=round(projected_gain, 2),\n        margin_s=round(margin, 2),\n    )\n",
  },
  {
    capsuleId: "livef1-dedup",
    repoPath: "backend/app/analysis/common/dedup.py",
    moduleName: "livef1_dedup",
    digest: "68d5d5c6be345157689b72ff6cd0aa0c35b6efd22d793d51d8b998b9d5db9025",
    source: "\"\"\"Event identity + deduplication (Phase 2 contract).\n\nDeterministic event key format:\n\n    {session_id}|{event_type}|{identity}\n\nwhere `identity` is event-type-specific (documented in EVENT_DEFINITIONS.md).\nThe same real-world occurrence ALWAYS maps to the same key regardless of how\nmany polling cycles re-derive it; the deduper suppresses repeats while the\nkey stays in cache. Re-emission after eviction is possible for very long\nsessions - keys include lap/phase buckets so semantic repeats still differ.\n\"\"\"\n\nfrom __future__ import annotations\n\nfrom collections import OrderedDict\n\n\nclass EventDeduplicator:\n    def __init__(self, capacity: int = 50_000) -> None:\n        self._seen: OrderedDict[str, None] = OrderedDict()\n        self._capacity = capacity\n\n    @staticmethod\n    def build_key(session_id: str, event_type: str, identity: str) -> str:\n        return f\"{session_id}|{event_type}|{identity}\"\n\n    def is_duplicate(self, key: str) -> bool:\n        if key in self._seen:\n            self._seen.move_to_end(key)\n            return True\n        self._seen[key] = None\n        if len(self._seen) > self._capacity:\n            self._seen.popitem(last=False)\n        return False\n\n    def __len__(self) -> int:\n        return len(self._seen)\n",
  },
];

export const ADAPTER_DIGEST = "1c60030232fbd560d64c41dcadfbbc2ec4b50deeae53dcef0ddf37b5e1e7d2d0";

export const ADAPTER_SOURCE = "\"\"\"FRONTIER SOURCECORE — APPROVED ADAPTER (single source of truth).\n\nThis file is compiled into the browser worker by\n``scripts/sourcecore/build-capsules.mjs`` and imported directly by\n``scripts/sourcecore/run-native-reference.mjs``. Both runtimes therefore use\nbyte-identical adapter code, which removes a whole class of harness drift.\n\nThe adapter ONLY:\n  * constructs the original input dataclass / class,\n  * invokes the original approved entry point,\n  * serialises the result.\n\nIt never re-implements, shortcuts or approximates the algorithm. Any change\nhere is a manifest change and requires new reference vectors.\n\"\"\"\n\nfrom __future__ import annotations\n\nimport json\n\n\ndef _round_trip(value):\n    \"\"\"Force a JSON-safe representation so browser and native agree exactly.\"\"\"\n    return json.loads(json.dumps(value))\n\n\ndef run_undercut(mod, params):\n    data = mod.UndercutInput(\n        gap_to_rival_s=float(params[\"gap_to_rival_s\"]),\n        fresh_tyre_advantage_s_per_lap=float(params[\"fresh_tyre_advantage_s_per_lap\"]),\n        assumed_laps_until_rival_pits=int(params[\"assumed_laps_until_rival_pits\"]),\n    )\n    analysis = mod.analyze(data)\n    return {\n        \"is_viable\": bool(analysis.is_viable),\n        \"projected_gain_s\": float(analysis.projected_gain_s),\n        \"margin_s\": float(analysis.margin_s),\n    }\n\n\ndef run_dedup(mod, params, events):\n    capacity = int(params[\"capacity\"])\n    deduper = mod.EventDeduplicator(capacity=capacity)\n\n    trace = []\n    duplicates = 0\n    unique = 0\n    evicted_and_reobserved = []\n\n    for index, event in enumerate(events):\n        key = mod.EventDeduplicator.build_key(\n            event[\"sessionId\"], event[\"eventType\"], event[\"identity\"]\n        )\n        was_duplicate = deduper.is_duplicate(key)\n        if was_duplicate:\n            duplicates += 1\n        else:\n            unique += 1\n            if index > 0 and any(entry[\"key\"] == key for entry in trace):\n                # The key was observed before, yet is_duplicate() returned False:\n                # the real implementation evicted it from the bounded cache.\n                evicted_and_reobserved.append(key)\n        trace.append(\n            {\n                \"index\": index,\n                \"key\": key,\n                \"is_duplicate\": bool(was_duplicate),\n                \"cache_size\": len(deduper),\n            }\n        )\n\n    return {\n        \"incoming\": len(events),\n        \"unique\": unique,\n        \"duplicates\": duplicates,\n        \"duplicate_rate\": (duplicates / len(events)) if events else 0.0,\n        \"final_cache_size\": len(deduper),\n        \"capacity\": capacity,\n        \"capacity_respected\": len(deduper) <= capacity,\n        \"evicted_and_reobserved\": evicted_and_reobserved,\n        \"events\": trace,\n    }\n\n\ndef dispatch(capsule_id, mod, params_json, events_json):\n    \"\"\"Invoke the allowlisted capsule. Returns a JSON string.\"\"\"\n    params = json.loads(params_json)\n    if capsule_id == \"racemind-undercut\":\n        return json.dumps(_round_trip(run_undercut(mod, params)), sort_keys=True)\n    if capsule_id == \"livef1-dedup\":\n        events = json.loads(events_json) if events_json else []\n        return json.dumps(_round_trip(run_dedup(mod, params, events)), sort_keys=True)\n    raise ValueError(\"capsule is not in the approved adapter allowlist: \" + str(capsule_id))\n";

export function packagedSourceFor(capsuleId: string): PackagedSource | null {
  return PACKAGED_SOURCES.find((entry) => entry.capsuleId === capsuleId) ?? null;
}
