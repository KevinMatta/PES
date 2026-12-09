# Example pack

A pack is how a team adopts PES for its own ecosystem without forking it: keep this folder in your own private
repository and point PES at it. A pack adds standards, checks, profiles and skills; it can never replace or weaken
the ones PES ships.

```bash
export PES_PACKS=/path/to/this/folder      # PowerShell: $env:PES_PACKS = "C:\path\to\this\folder"
pes info packs                             # what is loaded
pes standards verify                       # also runs your rule's pass/fail examples
pes validate                               # in a .NET project, your rule now applies
```

| To add | Put it in |
|---|---|
| A standard (use your own prefix, not `PES-`) | `standards/<category>/<name>.md` |
| A rule for a stack PES already has | `plugins/<stack>/checks.d/<name>.toml` |
| Examples that prove the rule | `plugins/<stack>/tests/<check-id>/{pass,fail}/` |
| A profile that selects which standards apply | `profiles/<name>.toml` |
| Skills for agents | `skills/` |

To make a team member's PES pick it up without the variable, clone it under `~/.pes/packs/`.
