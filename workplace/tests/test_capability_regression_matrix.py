"""Traceability gate ensuring all 52 capabilities in capabilities.json have Rust regression tests."""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CAPABILITIES_JSON = ROOT / "workplace" / "portal" / "content" / "capabilities.json"
LEGAL_MATRIX_JSON = ROOT / "workplace" / "portal" / "content" / "capability_legal_matrix.json"
RUST_SUITE = ROOT / "workplace" / "crates" / "percipience-cli" / "tests" / "test_capability_regression_suite.rs"


def test_all_52_capabilities_have_regression_tests_and_compliance_mapping():
    caps_data = json.loads(CAPABILITIES_JSON.read_text(encoding="utf-8"))
    caps = caps_data["capabilities"]
    assert len(caps) == 52, f"Expected 52 capabilities, found {len(caps)}"

    rust_src = RUST_SUITE.read_text(encoding="utf-8")
    rust_test_fns = set(re.findall(r"fn\s+(cap_\d{2}_[a-z0-9_]+)\s*\(", rust_src))

    legal_data = json.loads(LEGAL_MATRIX_JSON.read_text(encoding="utf-8"))
    mapped_caps = set()
    for subsystem in legal_data.get("capabilities", []):
        for cid in subsystem.get("cap_ids", []):
            mapped_caps.add(cid.lower().replace("-", "_"))

    missing_tests = []
    missing_compliance = []
    for cap in caps:
        cid = cap["id"]
        if not any(fn.startswith(f"{cid}_") for fn in rust_test_fns):
            missing_tests.append(cid)
        if cid not in mapped_caps:
            missing_compliance.append(cid)

    assert not missing_tests, f"Capabilities missing Rust regression tests: {missing_tests}"
    assert not missing_compliance, f"Capabilities missing compliance mapping: {missing_compliance}"
