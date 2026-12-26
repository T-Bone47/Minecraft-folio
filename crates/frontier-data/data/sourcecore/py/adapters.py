"""FRONTIER SOURCECORE — APPROVED ADAPTER (single source of truth).

This file is compiled into the browser worker by
``scripts/sourcecore/build-capsules.mjs`` and imported directly by
``scripts/sourcecore/run-native-reference.mjs``. Both runtimes therefore use
byte-identical adapter code, which removes a whole class of harness drift.

The adapter ONLY:
  * constructs the original input dataclass / class,
  * invokes the original approved entry point,
  * serialises the result.

It never re-implements, shortcuts or approximates the algorithm. Any change
here is a manifest change and requires new reference vectors.
"""

from __future__ import annotations

import json


def _round_trip(value):
    """Force a JSON-safe representation so browser and native agree exactly."""
    return json.loads(json.dumps(value))


def run_undercut(mod, params):
    data = mod.UndercutInput(
        gap_to_rival_s=float(params["gap_to_rival_s"]),
        fresh_tyre_advantage_s_per_lap=float(params["fresh_tyre_advantage_s_per_lap"]),
        assumed_laps_until_rival_pits=int(params["assumed_laps_until_rival_pits"]),
    )
    analysis = mod.analyze(data)
    return {
        "is_viable": bool(analysis.is_viable),
        "projected_gain_s": float(analysis.projected_gain_s),
        "margin_s": float(analysis.margin_s),
    }


def run_dedup(mod, params, events):
    capacity = int(params["capacity"])
    deduper = mod.EventDeduplicator(capacity=capacity)

    trace = []
    duplicates = 0
    unique = 0
    evicted_and_reobserved = []

    for index, event in enumerate(events):
        key = mod.EventDeduplicator.build_key(
            event["sessionId"], event["eventType"], event["identity"]
        )
        was_duplicate = deduper.is_duplicate(key)
        if was_duplicate:
            duplicates += 1
        else:
            unique += 1
            if index > 0 and any(entry["key"] == key for entry in trace):
                # The key was observed before, yet is_duplicate() returned False:
                # the real implementation evicted it from the bounded cache.
                evicted_and_reobserved.append(key)
        trace.append(
            {
                "index": index,
                "key": key,
                "is_duplicate": bool(was_duplicate),
                "cache_size": len(deduper),
            }
        )

    return {
        "incoming": len(events),
        "unique": unique,
        "duplicates": duplicates,
        "duplicate_rate": (duplicates / len(events)) if events else 0.0,
        "final_cache_size": len(deduper),
        "capacity": capacity,
        "capacity_respected": len(deduper) <= capacity,
        "evicted_and_reobserved": evicted_and_reobserved,
        "events": trace,
    }


def dispatch(capsule_id, mod, params_json, events_json):
    """Invoke the allowlisted capsule. Returns a JSON string."""
    params = json.loads(params_json)
    if capsule_id == "racemind-undercut":
        return json.dumps(_round_trip(run_undercut(mod, params)), sort_keys=True)
    if capsule_id == "livef1-dedup":
        events = json.loads(events_json) if events_json else []
        return json.dumps(_round_trip(run_dedup(mod, params, events)), sort_keys=True)
    raise ValueError("capsule is not in the approved adapter allowlist: " + str(capsule_id))
