"""Deterministic Hypothesis profile: same examples every run, no wall-clock deadlines."""

from hypothesis import settings

settings.register_profile("deterministic", derandomize=True, deadline=None, max_examples=100)
settings.load_profile("deterministic")
