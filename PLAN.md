# Plan

The phased work queue. Each task is one line that points to its spec, with its lane in brackets. Phases are `##` headings with checkboxes, so Space Command can read this file. Defects go in `BUGS.md`, what each component does today in `design/ARCHITECTURE.md` › Implementation status, and retired plans in `CHANGELOG.md`.

Authoring comes first, play second (Bruce, 2026-11-23). Each phase from 4 on says when it's done. Phase 7, the sample world, runs alongside Phases 4 to 6, and what Bruce needs while writing it can reorder their work. The console is where both happen. Engine work is done only when authoring, then play, needs it, never on its own until it needs refactoring. Each phase brings its own tests; the console's acceptance tests are transcripts (`design/CONSOLE_REQUIREMENTS.md` › REQ-CON-9).

## Phase 1 · Foundation

- [x] Done (squashed; 0.1.0–0.1.1, 2e4d080 to 41a583c): the build fixed, frontmatter-first content format and parser, real `validate` and `show` (a readable room view since 0.1.1), honest "not implemented" for `map`, `search` and `debug`, the design docs split. The original 20-day plan is in `git show 884ae96:tasks/cli-first-pass-TODO.md`.

## Phase 2 · Console shell

- [x] Done (squashed): 6 items, from `thwart edit` and `thwart play` handing off to the console to the transcript runner and parser tests; the full list is `git show a33296b:PLAN.md`.

## Phase 3 · Authoring

- [x] Done (squashed): 11 items, from the round-trip writer to line editing at the prompt; the full list is `git show a33296b:PLAN.md`.

## Phase 4 · World model

The engine side of `design/STATES.md` (run by the commander with the coder). Done when `validate` and `show` handle every construct in `design/STATES.md` except doors.

- [x] Done (squashed): play verbs, states, bundles and chapters, the `world/` folder, variables, templates and built-ins, visibility, ambiguity, links and tags, and `thwart show` for every kind of thing. The 0.7.0 to 0.14.0 list is in `git show e4e87e6:PLAN.md`; the rest is in `git show a33296b:PLAN.md`.

## Phase 5 · Authoring the model

The console side (Bruce with the console coder). Done when an author can build a bundle with states and a chapter, and run the world, without touching a file by hand. Done 2026-11-27.

- [x] Done (squashed): 29 items, among them `/restart`, the full-screen console, the `/` menu, the `game/` folder, renaming and removing with every reference updated, forgiving verbs, the world picker, doors named from both sides, `/start`, TO WRITE, objects that hold objects, question sets, scope with `/move`, bundle editing with `/state` and `/chapter`, the quick menu's hints, the editor's drop-down console and sidebar clicks; the full list is `git show a33296b:PLAN.md`, scope is in `git show c485a58:PLAN.md`, and the rest in `git show 2a7114b:PLAN.md`.

## Phase 6 · Doors and play

Done when a locked-door puzzle plays from both sides.

- [x] Done (squashed): 18 items, from doors as their own type and `## When:` sections to Rhai scripts, keys, `/add door`, `/validate`, the parser in the engine, and clocks with game time and weather (0.94.0); the full list is `git show a33296b:PLAN.md`, and clocks are in `git show c485a58:PLAN.md`.
- [ ] Try sections on real content with Bruce, then fold `design/SECTIONS.md` into the content requirements [commander, Bruce]
- [ ] Settle the player command open questions with Bruce: 1, 2, 3 and 5 settled 2026-11-25, 4 (game commands every client needs) to go [commander] (`design/PLAYER_COMMANDS.md` › Open questions)
- [ ] Multi-word verbs a world names (`#turn-on`), longest first, with built-in `look in` and `look under`; paused until Bruce restarts the coder [coder] (`design/PLAYER_COMMANDS.md` › Open question 5)
- [ ] `refuse: true` in a built-in verb's section stops the verb for that thing; paused until Bruce restarts the coder [coder] (`design/PLAYER_COMMANDS.md` › Open question 3)

## Phase 7 · A real sample world

The sample world is `escape-room`, the first test world (Bruce, 2026-12-03): the commander asks Bruce its questions, drafts it, and Bruce revises it, growing the engine and tooling as it needs. Done when it plays start to finish and has a transcript test.

- [x] Done (squashed): 19 items, the test world restarted and every playtest ask so far: `where`, `enter`, `look <direction>`, typo suggestions, `/list`, `/map` of the whole world, bare command names, prose room views, door states, `drop`, `give`, `talk`, `ask`, `take all`, `wait`, `again`, `it` and the story verbs, to 0.90.0; the full list is `git show a33296b:PLAN.md`, and the story verbs are in `git show c485a58:PLAN.md`.
- [ ] Write `escape-room`: questions first, then a draft for Bruce to revise; drafted 2026-12-05, waiting on Bruce's revision [commander, Bruce] (`design/TEST_WORLDS.md` › escape-room)
- [x] A transcript that plays it through, run as a test: `authors/mx/escape-room/transcripts/walkthrough.txt`, run on request with `cargo test --test transcripts -- --ignored` (33bcc80) [console] (REQ-CON-9)
- [ ] Decide what `escape-room` found: doors listed twice, a door's Here by side, typed codes, script states [commander, Bruce] (`design/TEST_WORLDS.md` › escape-room)
- [ ] Questions cascade by heading: a nearer set replaces a farther set's question of the same heading [coder] (REQ-CF-32)
- [x] A chapter scoped to an area applies together with the story's chapter, nearer in the cascade [coder] (`design/STATES.md` › Chapters)
- [ ] Review the built-in question content with Bruce, as the sample world uses it [commander, Bruce]
- [x] Decide principles 7, 11 and 12 and the rule for edits outside the console (Bruce, 2026-12-03)
- [x] Decide holes 1, 3 and 4 with Bruce: value tags, sections replace the description, endings tracked (Bruce, 2026-12-03)
- [x] Decide which sections show when several match: they cascade, one answer showing (Bruce, 2026-12-03)
- [x] Review the uses of `#`: a `validate` warning, no prefixes (Bruce, 2026-12-03)
- [x] Warn when one `#` name is used as two kinds [coder] (REQ-CF-35)
- [x] Text cascades: the nearest place answers, then the most tags [coder] (`design/SECTIONS.md` › Which files answer an action)
- [x] `## Here`: a thing's own line in its room, with a fixture world and transcript test [coder] (REQ-CF-33)
- [x] Hint when a room's section could be another thing's `## Here` [coder] (REQ-CF-34)
- [x] Value tags in headings: `@story.king:dead` [coder] (`design/SECTIONS.md` › Open questions, 1)
- [x] A matching description section replaces the description [coder] (`design/SECTIONS.md` › Open questions, 3)
- [ ] Develop endings with examples from the sample world [commander, Bruce] (`design/ENGINE_IMPROVEMENTS.md` › Endings)
- [x] Clean up the commander's inconsistencies, then message the coders theirs (34572aa; coders' fixes in 101206f and 5fdaf1a)

## Phase 8 · Text as data

Every sentence the engine, play and the console write comes from a text table with compiled-in defaults, the same shape everywhere (Bruce, 2026-11-24). Started 2026-11-24, at Bruce's go; done 2026-11-25. Done when no user-facing string is left in the source outside the defaults files and a test keeps it that way.

- [x] Done (squashed): 13 items, from the shared `Texts` type to the widened guard test, 2026-11-24 to 25; the full list is `git show 60c6e88:PLAN.md`. Thing-kind labels and tooling text went to Phase 11 (Bruce, 2026-11-25).

## Phase 9 · Writing helpers

AI tools for prose in edit mode, through a local Ollama first. Done when an author can review and rewrite a room's prose from the console.

- [ ] Review the model requirements with Bruce [commander] (`design/MODEL_REQUIREMENTS.md`)
- [ ] Review the writing helper requirements with Bruce [console] (REQ-CON-13 to 18)
- [ ] The models client, `[models]` config and a scripted fake for tests [coder] (REQ-LLM-1 to 7, 30)
- [x] Logs hold no story or personal details, the unknown-input log included, with tests (25c17d3, 11c3f5b; REQ-LLM-8 to 11, 31)
- [ ] `/model last` in memory only, and owner-only files for generated output [console, coder] (REQ-LLM-12, 13)
- [ ] Rewrite a room and write one from an outline [console] (REQ-LLM-16 to 19)
- [ ] Draw, with inline images and the viewer fallback [console, coder] (REQ-LLM-20, 28, 29)
- [ ] Review, rewrite, flesh out and apply a style [console] (REQ-CON-13 to 17)
- [ ] Styles as files in `world/styles/`, plus built-in styles any world can name, `wry-adventure` first [console, coder] (REQ-CON-18; `design/TEST_WORLDS.md` › escape-room, 6)
- [ ] Turning helpers on per world, with the service and model shown [console] (REQ-LLM-1, 4)

## Phase 10 · Authors and sharing

Done when a persona can package a world, and someone else can install it and play it.

- [x] Done (squashed): 4 items: personas, personal settings, packaging and installing, and play data kept apart; the full list is `git show a33296b:PLAN.md`.
- [ ] First run asks who's writing; `/author` switches persona; the status bar shows it; packaging says which contact details ship [console] (REQ-CON-34 to 37, REQ-WS-4)
- [ ] Author-only console features check `WorldEngine::is_author`; `authors:`, `thwart new` and the picker's `authors: $USER` are built (0.72.0 to 0.83.1) [console] (REQ-CON-55, REQ-WS-7)
- [ ] One command registry (built-ins, aliases, prefixes and did-you-mean done in 0.74.0; world commands and the config layer to go): every console command in a `type: command` file, world commands as `run:` lists for the world's authors, aliases, unique prefixes and did-you-mean (agreed by Bruce, 2026-11-24) [console] (REQ-CON-50 to 56)
- [ ] World commands MAY be Rhai scripts that read the world and run console commands, with the world scripts' limits (Bruce, 2026-11-24) [console] (`design/CONTENT_FORMAT.md` › type: command)

## Phase 11 · Tooling, as needed

Built when authoring or play asks for them, most likely as console commands. Until then they stay as they are.

- [x] Done (squashed): 4 items: the map, search, the location id check and CI, which Bruce turned off on 2026-11-25 in favour of the pre-push hook (`TESTING.md` › Before pushing); the full list is `git show a33296b:PLAN.md`.
- [ ] `CharacterEngine` wired into `show` and `validate --strict` [coder] (`design/ARCHITECTURE.md` › Character Engine)
- [ ] Read `thwart.toml` through `ConfigManager` [coder] (REQ-CFG-1)
- [ ] Validation warnings, author notes and `thwart` command-line output move to text tables (Bruce, 2026-11-24) [coder] (`design/ENGINE_TEXT.md` › Settled questions)
- [ ] The console's thing-kind labels ("world settings", "chapter overlay" and the rest in `world.rs`) move to `[console]`; they double as words authors type (`/edit room`), so this needs a text-aware label at six call sites (Bruce, 2026-11-25) [console] (`design/ENGINE_TEXT.md` › Settled questions)
- [ ] Proposing a rename when two kinds share an id [console] (`design/ENGINE_REQUIREMENTS.md` › Ids and values)
- [ ] `/move` and `/add` into an object, and held things in the sidebar [console] (REQ-CF-31)
- [ ] Showing a template or built-in in the console (`/template`) [console] (REQ-CF-21)
- [ ] Tag search, once designed with Bruce [console] (REQ-CF-30)
- [ ] Response hints: which responses an object needs and could have [console] (`design/STATES.md` › Responses)
- [ ] The quick menu's "add a reply", once response hints exist; its other entries are built (Bruce, 2026-11-25) [console] (`design/CONSOLE_REQUIREMENTS.md` › Quick menu, REQ-CON-68)

## Phase 12 · Models in play

Characters and objects improvise inside the author's limits, and players can peek. Done when a sample-world character voices and chooses with Ollama, and plays the same with models off.

- [ ] `## Improvise:` sections, voice and fallback [coder] (REQ-LLM-14, 15, 21 to 23, 25, 26)
- [ ] Choose from an author's outcome list [coder] (REQ-LLM-24)
- [ ] `/peek` [console, coder] (REQ-LLM-27)
- [ ] The game's model settings in `world.toml` [coder] (REQ-LLM-32)
- [ ] `/improvise test` [console] (REQ-LLM-33)
- [x] `peek` as an alias of `examine` [coder] (REQ-LLM-34)

## Phase 13 · Engine improvements

What the engine has been asked for but can't do yet, in one set of requirements (Bruce, 2026-12-03). Done when each section is agreed and built.

- [ ] Review the engine improvements with Bruce [commander] (`design/ENGINE_IMPROVEMENTS.md`)
- [ ] Pictures in the story: Markdown images, when they show, blocks for clients [coder] (REQ-EI-1 to 5)
- [ ] The PICTURE panel and `/pictures` [console] (REQ-EI-6)
- [ ] Pictures in packages and installs [coder] (REQ-EI-7)
- [ ] Character cards: the four parts, kept out of descriptions, and `## Card` for players [coder, console] (REQ-EI-8 to 11)
- [x] Retire `dialogue_tree` from the character model and parser [coder] (REQ-EI-12)
- [ ] Text tables as Markdown, with settings left in TOML [coder, console] (`design/ENGINE_TEXT.md` › Moving to Markdown)
- [ ] Notice renames made outside the console and offer to repair them [coder, console] (REQ-WS-10)
- [ ] Specify built games with Bruce [commander] (`design/ENGINE_IMPROVEMENTS.md` › Built games)
- [ ] Conversations across files: templates, states, chapters and topic files [coder, console] (REQ-EI-13 to 15)
- [ ] Specify scenes, storylines and character arcs with Bruce [commander] (`design/ENGINE_IMPROVEMENTS.md`)
- [ ] Behaviour between turns, once those are agreed [coder] (`design/ENGINE_IMPROVEMENTS.md` › Behaviour between turns)

## Phase 14 · Test worlds

Three small worlds that test the engine, the format and the tooling on real content, built in order, each tuning the tooling it needs (Bruce, 2026-12-03). Done when all three play through in transcripts.

- [ ] `escape-room`: Phase 7's sample world, tracked there
- [ ] `terminal`, the same way [commander, Bruce] (`design/TEST_WORLDS.md`)
- [ ] `castle`, an original quest, the same way [commander, Bruce] (`design/TEST_WORLDS.md`)

## Open questions

Open questions live with their component: `REQUIREMENTS.md` › 9, `design/STATES.md` (the world model), `design/CONTENT_REQUIREMENTS.md` (the format), `design/SECTIONS.md` (sections), `design/PLAYER_COMMANDS.md` (player commands), `design/CONSOLE_REQUIREMENTS.md` (the console), `design/MODEL_REQUIREMENTS.md` (models) and `design/ENGINE_IMPROVEMENTS.md` (engine work under review). `design/GAPS.md` gathers the holes across them.
