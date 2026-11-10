#!/usr/bin/env python3
"""Verify high-level Python discovery against a real native build and optional Java JSON."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "bindings" / "python"))

from orderflow import adapter_inventory, wire_profile, wire_profile_inventory  # noqa: E402


def verify(library_path: str, nasdaq_compiled: bool | None = None) -> dict:
    """Check inventory/query parity, conservative metadata and input rejection."""
    inventory = wire_profile_inventory(library_path)
    assert inventory["schema_version"] == 1
    profiles = inventory["profiles"]
    assert inventory["total_count"] == len(profiles) == 3
    assert inventory["compiled_count"] == sum(p["compiled"] for p in profiles)
    assert len({p["profile_id"] for p in profiles}) == len(profiles)
    assert {p["provider_id"] for p in profiles} == {"nasdaq", "cme"}
    for profile in profiles:
        for _ in range(2):
            assert wire_profile(profile["profile_id"], library_path) == profile
        assert profile["quality"] == "experimental"
        assert profile["evidence"] and profile["limitations"]
        assert profile["unknown_message_policy"] == "reject"
        assert not profile["supports_snapshot_recovery"]
        assert not profile["supports_replay"]
        if profile["provider_id"] == "nasdaq":
            assert profile["feature"] == "nasdaq_itch"
            assert profile["wire_price_decimal_places"] == 4
            if nasdaq_compiled is not None:
                assert profile["compiled"] is nasdaq_compiled
        else:
            assert profile["compiled"] and profile["feature"] is None
            assert profile["wire_price_decimal_places"] is None
            assert profile["supported_message_types"] == ["46"]
    for unknown in ["unknown", "用户\"\n", profiles[0]["profile_id"].upper(), " " + profiles[0]["profile_id"]]:
        assert wire_profile(unknown, library_path) is None
    # Invalid identifiers fail before a missing native library can be loaded.
    for invalid in [None, 7, "", "prefix\0suffix", "\ud800"]:
        try:
            wire_profile(invalid, library_path="/missing/orderflow-library")
        except (TypeError, ValueError):
            pass
        else:
            raise AssertionError(f"accepted malformed profile identifier: {invalid!r}")
    legacy = adapter_inventory(library_path)
    assert {a["provider_id"] for a in legacy["adapters"]} == {"mock", "rithmic", "cqg", "binance"}
    return inventory


def main() -> None:
    """Run a feature-matrix build check and compare Java's parsed JSON when supplied."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", required=True)
    parser.add_argument("--nasdaq-compiled", choices=["true", "false"])
    parser.add_argument("--java-inventory", type=Path)
    args = parser.parse_args()
    expected = None if args.nasdaq_compiled is None else args.nasdaq_compiled == "true"
    inventory = verify(args.library, expected)
    if args.java_inventory:
        assert inventory == json.loads(args.java_inventory.read_text(encoding="utf-8"))
    print("wire-profile Python/native parity: PASS")


if __name__ == "__main__":
    main()
