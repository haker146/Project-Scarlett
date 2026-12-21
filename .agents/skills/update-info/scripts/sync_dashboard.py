#!/usr/bin/env python3
"""Sync and validate Project Scarlett dashboard JSON <-> HTML with deduplicated Inbox triage items."""

import argparse
import datetime
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[4]
STATUS_PATH = ROOT / "docs" / "status.json"
DASHBOARD_PATH = ROOT / "docs" / "SCARLETT_DASHBOARD.html"
INBOX_SPRINT_ID = "Inbox (do oceny)"
SCRIPT_RE = re.compile(
    r'(<script\s+id="scarlett-status-data"\s+type="application/json">\s*)(.*?)(\s*</script>)',
    re.DOTALL,
)
REQUIRED_KEYS = ("id", "title", "status", "priority", "category", "what", "sprint", "source")
VALID_STATUSES = {"triage", "done", "local", "planned", "future", "skipped"}
VALID_PRIORITIES = {"P0", "P1", "P2", "P3"}
VALID_CACHE = {"NONE", "FULL", "MIXED"}


def ensure_inbox_sprint(data: dict) -> None:
    sprints = data.setdefault("sprints", [])
    if not any(s.get("id") == INBOX_SPRINT_ID for s in sprints):
        sprints.insert(
            0,
            {
                "id": INBOX_SPRINT_ID,
                "name": "Inbox — Nowe z upstreamów",
                "goal": (
                    "Nowości z LMB/VODKA dopisane przez /update-info. "
                    "Czekają na ocenę (Plusy/Minusy) i przydział do sprintu lub Pominięte."
                ),
                "cache": "MIXED",
            },
        )


def validate(data: dict) -> None:
    sprint_ids = {s["id"] for s in data.get("sprints", [])}
    seen_ids = set()
    for it in data.get("items", []):
        missing = [k for k in REQUIRED_KEYS if not it.get(k)]
        if missing:
            raise ValueError(f"Item {it.get('id', '?')} missing required keys: {missing}")
        if it["id"] in seen_ids:
            raise ValueError(f"Duplicate item id: {it['id']}")
        seen_ids.add(it["id"])
        if it["sprint"] not in sprint_ids:
            raise ValueError(f"Item {it['id']} references unknown sprint: {it['sprint']!r}")
        if it["status"] not in VALID_STATUSES:
            raise ValueError(f"Item {it['id']} invalid status: {it['status']!r}")
        if it["priority"] not in VALID_PRIORITIES:
            raise ValueError(f"Item {it['id']} invalid priority: {it['priority']!r}")
        if it.get("cache", "NONE") not in VALID_CACHE:
            raise ValueError(f"Item {it['id']} invalid cache: {it.get('cache')!r}")


def sync_html(data: dict) -> None:
    html = DASHBOARD_PATH.read_text(encoding="utf-8")
    m = SCRIPT_RE.search(html)
    if not m:
        raise RuntimeError('Missing <script id="scarlett-status-data"> in SCARLETT_DASHBOARD.html')
    payload = json.dumps(data, ensure_ascii=False, indent=2)
    # Prevent accidental </script> termination inside JSON strings
    payload = payload.replace("</", "<\\/")
    new_html = html[: m.start(2)] + payload + html[m.end(2) :]
    DASHBOARD_PATH.write_text(new_html, encoding="utf-8")

    # Verify exact round-trip parity
    verify_html = DASHBOARD_PATH.read_text(encoding="utf-8")
    vm = SCRIPT_RE.search(verify_html)
    if not vm or json.loads(vm.group(2)) != data:
        raise RuntimeError("Round-trip parity check failed after syncing HTML!")


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate and sync Scarlett status.json & dashboard HTML.")
    parser.add_argument("--add", help="Path to JSON file containing a list of new upstream items to add to Inbox.")
    parser.add_argument("--set-lmb", help="Update upstreams.base_lmb_latest value.")
    parser.add_argument("--set-vodka-main", help="Update upstreams.ref_vodka_main value.")
    parser.add_argument("--set-vodka-tags", nargs="*", help="Update upstreams.ref_vodka_tags_ahead list.")
    parser.add_argument("--check", action="store_true", help="Only validate JSON + HTML parity without writing.")
    args = parser.parse_args()

    data = json.loads(STATUS_PATH.read_text(encoding="utf-8"))

    if args.check:
        validate(data)
        html = DASHBOARD_PATH.read_text(encoding="utf-8")
        m = SCRIPT_RE.search(html)
        if not m:
            print("ERROR: Missing script tag in SCARLETT_DASHBOARD.html", file=sys.stderr)
            return 1
        if json.loads(m.group(2)) != data:
            print("ERROR: status.json and SCARLETT_DASHBOARD.html JSON differ!", file=sys.stderr)
            return 1
        print(f"OK: valid & synced ({len(data['items'])} items, {len(data['sprints'])} sprints)")
        return 0

    changed = False
    ensure_inbox_sprint(data)

    upstreams = data.setdefault("upstreams", {})
    if args.set_lmb and upstreams.get("base_lmb_latest") != args.set_lmb:
        upstreams["base_lmb_latest"] = args.set_lmb
        changed = True
    if args.set_vodka_main and upstreams.get("ref_vodka_main") != args.set_vodka_main:
        upstreams["ref_vodka_main"] = args.set_vodka_main
        changed = True
    if args.set_vodka_tags is not None and upstreams.get("ref_vodka_tags_ahead") != args.set_vodka_tags:
        upstreams["ref_vodka_tags_ahead"] = args.set_vodka_tags
        changed = True

    added = []
    skipped_dups = []
    if args.add:
        incoming = json.loads(pathlib.Path(args.add).read_text(encoding="utf-8"))
        if isinstance(incoming, dict):
            incoming = [incoming]
        existing_ids = {it["id"] for it in data.get("items", [])}
        existing_refs = {it.get("upstream_ref") for it in data.get("items", []) if it.get("upstream_ref")}
        for raw in incoming:
            it = dict(raw)
            it.setdefault("phase", "Upstream Inbox")
            it.setdefault("sprint", INBOX_SPRINT_ID)
            it.setdefault("status", "triage")
            it.setdefault("cache", "MIXED")
            it.setdefault("fidelity", "ok")
            ref = it.get("upstream_ref")
            if it["id"] in existing_ids or (ref and ref in existing_refs):
                skipped_dups.append(it["id"])
                continue
            data["items"].append(it)
            existing_ids.add(it["id"])
            if ref:
                existing_refs.add(ref)
            added.append(it["id"])
            changed = True

    if changed:
        data["updated"] = datetime.date.today().isoformat()

    validate(data)
    STATUS_PATH.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    sync_html(data)
    print(f"OK: synced {len(data['items'])} items (added={len(added)} {added}, skipped_dups={len(skipped_dups)} {skipped_dups})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
