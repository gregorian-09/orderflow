#!/usr/bin/env python3
"""Unit tests for mixed-version Rust workspace synchronization."""

from __future__ import annotations

import unittest

import sync_binding_versions


class SyncBindingVersionsTests(unittest.TestCase):
    """Covers established and independently versioned crate families."""

    def test_effective_crate_versions_follow_each_manifest(self) -> None:
        """Workspace inheritance and explicit crate versions remain distinct."""
        versions = sync_binding_versions.rust_crate_versions("0.5.0")
        self.assertEqual(versions["of_core"], "0.6.1")
        self.assertEqual(versions["of_adapters"], "0.6.1")
        self.assertEqual(versions["of_persist"], "0.6.1")
        self.assertEqual(versions["of_signals"], "0.6.1")
        self.assertEqual(versions["of_runtime"], "0.6.1")
        self.assertEqual(versions["of_ffi_c"], "0.6.1")
        self.assertEqual(versions["of_analytics"], "0.2.0")
        self.assertEqual(versions["of_execution_core"], "0.2.1")
        self.assertEqual(versions["of_execution"], "0.2.1")
        self.assertEqual(versions["of_execution_algos"], "0.1.1")
        self.assertEqual(versions["of_execution_adapters"], "0.2.1")
        self.assertEqual(versions["of_fix"], "0.1.1")
        self.assertEqual(versions["of_persist_parquet"], "0.2.0")

    def test_internal_dependency_versions_match_target_crates(self) -> None:
        """Every crate/example path dependency matches its target version."""
        changed = sync_binding_versions.sync_rust_internal_dependency_versions(
            sync_binding_versions.read_versions()["rust"], check=True
        )
        self.assertEqual(changed, 0)


if __name__ == "__main__":
    unittest.main()
