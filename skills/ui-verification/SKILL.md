---
name: ui-verification
description: Use after changing anything a user sees in a web app, to run it and prove the behaviour with `pes ui` before reporting the task as done.
---
# UI verification

Tests and type checks do not show that a screen works. Use the app.

1. Read `FEATURES.md` to find the route and the folder for the feature.
2. Start the dev server (see the project README) and keep it running.
3. `pes ui open <url>` then `pes ui snapshot`. The snapshot is one line per element with a ref such as `e6`.
4. Do what the user would do: `pes ui fill <label> <text>`, `pes ui click <name or ref>`.
5. State what must appear with `pes ui expect "<text>"`. It fails if the text never shows.
6. `pes ui errors` must report 0 errors.
7. `pes ui screenshot proof/<change>.png` and attach it to the report (`PES-AI-006`).
8. `pes ui close`.

If a step fails, fix the product code, not the check. Report the states you did not exercise.
