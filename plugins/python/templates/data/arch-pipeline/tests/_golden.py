"""Golden-file helper: compare output with a committed file; regenerate with UPDATE_GOLDEN=1."""

import os
from pathlib import Path


def assert_matches_golden(actual: str, golden: Path) -> None:
    if os.environ.get("UPDATE_GOLDEN") == "1":
        golden.parent.mkdir(parents=True, exist_ok=True)
        golden.write_text(actual, encoding="utf-8", newline="\n")
    assert actual == golden.read_text(encoding="utf-8"), (
        f"output differs from {golden.name}; rerun with UPDATE_GOLDEN=1 if the change is intended"
    )
