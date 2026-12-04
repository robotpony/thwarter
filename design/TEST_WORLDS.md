# Test worlds

Three small worlds written to test the engine, the content format and the tooling against real content, built one after another, each expanding and tuning the tooling as it needs (Bruce, 2026-12-03). They're working examples, like `authors/mx/test-world/`, not finished games. Each one ends with a transcript that plays it through, so it keeps working as the engine changes.

They live beside the test world, in `authors/mx/<world>/`. Engine tests keep their own fixture worlds under `tests/`; these worlds test the whole path an author takes.

## Order and what each one tests

| # | World | Premise | Tests most |
|---|---|---|---|
| 1 | `escape-room` | Locked in one or two rooms; find, combine and open your way out. | States, `## Here` and cascading text, objects holding objects, hidden and faint things, `search`, keys and locks, a Rhai combination lock, value tags (`@story.code-found`), and a state-based ending |
| 2 | `terminal` | Find a working terminal and hack your way out of the game itself. | Chapters (outside and inside the system), talk topics and conversations across files, scripts for passwords, text tables reworded as the game's own voice changes, `{{ }}` variables, and later `## Improvise:` for the terminal's replies |
| 3 | `castle` | Cross a small kingdom to reach a castle and bring something home. Original, in the spirit of early graphical adventures: no characters, map or objects from an existing game. | Size: many rooms and areas, the map and search tools, doors and coloured keys, carrying and dropping, a creature that moves on a clock (behaviour between turns), templates for repeated things, and several endings |

Each world SHOULD be small enough to finish in a sitting, and SHOULD use every feature in its row at least once, so a gap shows up as a missing line in its transcript.

## How each one is built

1. Ask Bruce the world's questions before drafting: premise, rooms, the puzzle chain, the ending, and anything the row above leaves open.
2. Draft the outline and files in the console, as an author would; Bruce revises.
3. Note every place the tooling or format gets in the way, and file each as a `PLAN.md` item or `BUGS.md` entry for its owner, fixing the docs where the world shows a rule is wrong.
4. Record a transcript that plays it start to finish (REQ-CON-9).
5. Move on to the next world.

## Open questions

1. ~~Who writes each world?~~ Settled by Bruce, 2026-12-03: the commander drafts each one and Bruce revises it, and the commander asks Bruce its questions before starting each draft.
2. ~~Is Phase 7's sample world separate?~~ Settled by Bruce, 2026-12-03: `escape-room` is Phase 7's sample world.
