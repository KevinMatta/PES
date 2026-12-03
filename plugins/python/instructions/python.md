## Python (3.14, uv)
- Layout: `src/<pkg>/` (src layout, typed: `py.typed`), `tests/` (pytest). Setup: `uv sync`. Check: `uv run ruff check && uv run ruff format --check && uv run mypy && uv run pytest`. Audit: `uv audit`.
- Versions: pinned with `==` in `pyproject.toml`; `uv.lock` is committed; interpreter in `.python-version`. Add dependencies with `uv add <pkg>==<version>`.
- Lint/types are configured only in `pyproject.toml` (ruff: C901 <= 10, 4 args, 3 nested blocks, bandit `S`, no `print`, no blind `except`; mypy `--strict`). Fix the code; never add `# noqa` or `# type: ignore`.
- Log with `logging.getLogger(__name__)`; never `print` (CLI output goes through `output.py` only). Raise specific exceptions; never `except:` or `except Exception: pass`. No `eval`/`exec`.
- Architecture rules live in `tests/test_architecture.py` (import graph, `tests/_archlib.py`); extend them when adding a layer, slice or stage.
- Services: wire routers only in `main.py`; `create_app` mounts them behind `require_auth` (deny by default). Validate inputs with pydantic models; errors are RFC 9457 problem details.
- Tests are deterministic: inject clocks/sleeps, no real network; golden files regenerate only with `UPDATE_GOLDEN=1` and a reviewed diff.
