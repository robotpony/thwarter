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

## escape-room

Drafted by the commander on 2026-12-05 for Bruce to revise, in `authors/mx/escape-room/`, with a playthrough in `transcripts/walkthrough.txt`.

Bruce's answers (2026-12-05):
- **Premise.** The player is a new author trying thwarter's demo. Something goes wrong and they're locked inside it.
- **Size.** One room, the Demo Room, and one room to win in, the Green Room, whose noticeboard explains to authors how each puzzle was built.
- **Puzzles.** Five: read the manual, search for the faint note, peel the sticker off the sign, ask the duck once the note's been read, then set three dials to open the lockbox. Its key opens the EXIT door.
- **Clock.** 48 hours of game time, counted in turns rather than real time: 24 minutes a turn, 120 turns, with warnings at 24, 8 and 2 hours left (`world/cleanup/`).
- **Prose.** Full prose in a reusable style, the first being `wry-adventure`: brief, dry and a little absurd, like the parser games of the early 1980s (`world/styles/wry-adventure.md`).

What drafting it found. Engine bugs are in `BUGS.md` (nine, dated 2026-12-05; all but the state-named-like-its-action one fixed in 53f3ba0 and 33bcc80); the rest is here until Bruce decides:
1. **A door is listed twice.** Its `sides:` give each room's direction, and each room's `connections:` must name the door again, or `validate` warns. Should `sides:` alone make the exits?
2. **A door's `## Here` shows from both rooms.** The open door's sentence reads the same from the Demo Room and the Green Room, so it has to suit both. Should a door's Here sentence be able to differ by side?
3. **A code can't be typed.** `enter cog star moon` or `set dial to moon` doesn't parse, since an action takes a thing and a `with` thing, never free text. The draft uses three dials you turn. Is that enough, or should verbs take a typed word or number?
4. **Script states need files.** A dial's `become("cog")` fails unless a file or `becomes:` names `cog`, so the dial template is a bundle of four empty state files. Names in `become()` could count, as `becomes:` does.
5. **Nothing ends.** The Green Room says the game is over, but play goes on, and the cleanup still fires there. The losing state leaves the room's things listed in the grey. This is the endings example `design/ENGINE_IMPROVEMENTS.md` › Endings asked for.
6. **Styles aren't read yet.** `style: wry-adventure` in `world/index.md` warns as unknown (REQ-CON-18), and a style lives in one world. Bruce wants styles reused across worlds and by Claude sessions, so a built-in set is proposed (`PLAN.md` › Phase 9).
7. ~~**World transcripts don't run.**~~ Settled by the console coder in 33bcc80: `cargo test --test transcripts -- --ignored` runs each world walkthrough, kept out of the default run since Bruce revises the world (REQ-CON-9).

## Open questions

1. ~~Who writes each world?~~ Settled by Bruce, 2026-12-03: the commander drafts each one and Bruce revises it, and the commander asks Bruce its questions before starting each draft.
2. ~~Is Phase 7's sample world separate?~~ Settled by Bruce, 2026-12-03: `escape-room` is Phase 7's sample world.
