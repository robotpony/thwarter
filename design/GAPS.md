# Gaps: holes, inconsistencies and principle strain

A review of every working doc against the principles and against each other, done by the commander on 2026-12-03 at Bruce's request, with two read-only reviewers and spot checks against the code. Every finding has a `path:line` from that day; lines move, so search for the quoted text if one has drifted. A finding is struck through here once it's fixed, and this file goes in `CHANGELOG.md` › Removed when nothing open is left.

## Summary

The docs agree on how play works. Where they drift is status: about forty places still say "not built", "proposed" or "waits on" for things that are built or settled, and a dozen contradict each other outright. Most of that is the commander's to clean up in one pass.

The holes that matter soonest are in the model, not the text. Story values can be set but nothing can test them. At least five rules decide which section answers when several match. No doc says how a game ends. The save format has no schema while Phases 12 and 13 keep adding to it. No single table says what each file and folder in a world is.

Two principles no longer described the design: principle 7 listed a condition language the docs had grown past, and principle 11 was contradicted by the TOML text tables. Bruce settled both on 2026-12-03, with principle 12 and a rule for edits outside the console (› Proposed changes).

## Principles

### Where the design strains a principle

| Principle | Strain | Where |
|---|---|---|
| 1 Lineage only | A reply can come from the thing used (`hit window with stick`), a sibling, not an ancestor. `@thing:state` lets any file read any other thing's state. | `design/ENGINE_REQUIREMENTS.md:81`, `:75` |
| 2 Explicit | States appear without a file because a `becomes:` names one. Template bundles pass down states and scripts nobody sees until `/template` exists. A reply can be reworded at five levels with no general "where did this come from" view; only conversations have one (REQ-EI-15). | `design/SECTIONS.md:131`, `design/STATES.md:231`, `PLAN.md:91`, `design/ENGINE_REQUIREMENTS.md:103` |
| 2 Explicit | Ids: REQ-ENG-12 says an id comes only from the file, REQ-ENG-69 and `STATES.md:49` give a folder's name. REQ-CF-2 says a missing id fails to load. | `design/ENGINE_REQUIREMENTS.md:24`, `:76`; `design/CONTENT_REQUIREMENTS.md:12` |
| 3 Predictable from the tree | Chapter changes can sit in a thing's own file as `## When: #<chapter>`. Proposed topic files decide when they apply by frontmatter, not position. `#` means a state, action, outcome, reason, chapter, topic, engine moment or Obsidian tag, and a state and a chapter of one name collide silently. | `design/SECTIONS.md:185`, `design/ENGINE_IMPROVEMENTS.md` REQ-EI-14, `design/ENGINE_REQUIREMENTS.md:87` |
| 4 Files and values | Sections became a third channel for small changes, and the principle names only two. | `design/SECTIONS.md:185` |
| 5 against 9 | Principle 5 sends structure changes through commands; principle 9 invites Obsidian. A rename in Obsidian fixes `[[links]]` but not `id:`, `objects:` or `becomes:`, which only the console rewrites. No id grammar exists: the test world now has `id: Master Bedroom`, which can't be written as `@Master Bedroom`. | `design/ENGINE_REQUIREMENTS.md:57`, `:42`; `authors/mx/test-world/Master Bedroom.md` |
| 7 Small conditions | The principle lists `requires: { has }`, `When:` and `Unless:`. The docs have added `@thing:state`, chapter, outcome and reason tags, reserved tags, `#arrive`, `@used` and clocks, and propose gate blocks, `refuse:`, `## Improvise:` with `choose:`, topic-file conditions and storyline beats. Nothing sets a limit. | `REQUIREMENTS.md:37`; `design/ENGINE_REQUIREMENTS.md:73-81`, `:103`; `design/SECTIONS.md:79`, `:192` |
| 8 and 11 Prose in Markdown | Every built-in sentence and room template is TOML (`[play]`, `[engine]` in `world.toml`), and a world-wide reword can only be done there. A persona's bio may get "a TOML form". | `design/ENGINE_TEXT.md:26-30`, `design/CONTENT_FORMAT.md:505-527`, `design/CONTENT_REQUIREMENTS.md:26` |
| 9 Any Markdown tool | Bundles name every file `index.md`, so Obsidian can't resolve `[[bread]]` to `bread/index.md` (unverified), which undercuts REQ-CF-26's reason. Image and link paths "from the world's root" break previews that resolve from the file. Hugo would publish ` ```rhai `, ` ```thwarter `, `## Improvise:` and card sections as visible text, spoilers included. | `design/CONTENT_REQUIREMENTS.md:60`, `:62`; REQ-EI-1; `design/SECTIONS.md:142` |
| 10 Chunks | Scripts can't be chunked: one `actions.rhai` or block per thing, and state and chapter files can't add functions. Question sets don't merge, so adding one question means copying the set. Story values are declared in one file. REQ-ENG-11 forbids anything else in a bundle, so `talk/` (and `actions.rhai`) break it. | `design/ENGINE_REQUIREMENTS.md:86`, `:23`; `design/CONTENT_FORMAT.md:454`; `design/CONTENT_REQUIREMENTS.md:48` |
| 10 Chunks | "The more specific part winning" meets five different rules for several matching sections (› Holes, 2). | |

Principle 6 holds everywhere, though play keeps adding to the game state with no schema (› Holes, 6).

### Tensions the docs settle silently

1. ~~**5 against 9:** restructuring outside the console.~~ Settled: REQ-WS-10.
2. **4 against 9:** states as files make bundles, and bundles make `index.md`, which Obsidian identifies poorly.
3. ~~**11 against the text tables.**~~ Settled: they move to Markdown.
4. **10 against 3:** the more places can answer, the less the tree predicts. REQ-EI-15's "which file said this" is the counterweight; every chunking feature probably needs one.
5. **7 against storylines:** progress needs conditions. Proposed: more tags the engine sets (`#asked`, `#acted`, `#arrive`), never operators.
6. **7 against 2:** hard cases go to Rhai, which `/inspect` can't explain.

### Proposed changes to the principles

All four decided by Bruce, 2026-12-03, and written into `REQUIREMENTS.md` › 4. Principles:
1. ~~Principle 7~~ restated as the language it is; values come next; it grows only by tags the engine sets, never by operators.
2. ~~Principle 11~~ holds without exception: the text tables move to Markdown (`design/ENGINE_TEXT.md` › Moving to Markdown), because games are built and bundled for play. The build is a new hole (› Holes, 21).
3. ~~Principle 12, degrade well~~ added.
4. ~~5 against 9~~ settled: an edit outside the console is noticed and repaired, never refused (principle 5, REQ-WS-10).

## Holes

Ranked by when `PLAN.md` needs them.

| # | Hole | Needed by | Where it stands |
|---|---|---|---|
| 1 | ~~**Values can't gate anything.**~~ Settled 2026-12-03: `@story.king:dead` (SECTIONS Q1); to build. Before: `sets: { story.king: dead }` is write-only apart from `{{ }}`. Headings can't test values, `requires:` is only `has:`, scripts see only their own thing. | Phase 7 now | `design/ENGINE_REQUIREMENTS.md:81`, `:43`; `design/SECTIONS.md:184`; the lamp case at `design/CONTENT_FORMAT.md:295` |
| 2 | ~~**Which section answers.**~~ Settled 2026-12-03: text cascades and one answer shows, the nearest place winning, then the most tags (`design/SECTIONS.md` › Which files answer an action; principle 13). Things describe themselves in a room through `## Here` (REQ-CF-33). To build. Before: Every match in file order (REQ-ENG-36), one drawn by seed (REQ-ENG-66), first on the chain then most tags (REQ-ENG-57), most specific file (REQ-EI-13), most specific (REQ-LLM-21), own over template (`STATES.md:193`). | Phase 7, before SECTIONS folds in | `design/ENGINE_REQUIREMENTS.md:73`, `:81`, `:103` |
| 3 | **Sections add or replace:** settled 2026-12-03, a matching description section replaces the description (SECTIONS Q3). Still open: gate blocks, and replacing `actions:` with blocks; REQ-CF-6, 17, 28, 29 wait on it. | Phase 6 fold-in | `design/SECTIONS.md:79-81`, `:186-192`; `PLAN.md:36` |
| 4 | **How a game ends:** tracked as needing development, state-based, with examples (`design/ENGINE_IMPROVEMENTS.md` › Endings); no built-ins until a larger world shows what they should be (Bruce, 2026-12-03). Before: No doc covers winning, losing, endings or credits. `game.score` exists but nothing an author writes can set it. | Phase 7 ("plays start to finish") | `design/STATES.md:363`, `:371` |
| 5 | **Content tests for authors.** Transcripts live in the repo's `tests/`; nothing says a world can carry its walkthrough, how it runs, or whether it ships. | Phase 7 transcript, Phase 10 | `design/UNIT_TESTS.md:9`, `design/CLI_DESIGN.md:166` |
| 6 | **Save schema.** A field list in prose, already behind the code (`seed`, `entered`, `clocked`, `held`, `it`). Phases 12 and 13 add exchanges, pictures seen, people met, topics asked, storyline progress. No world version in a save. | Phases 12, 13 | `design/ENGINE_REQUIREMENTS.md:47`, `design/ARCHITECTURE.md:105`, `:152` |
| 7 | **Format versions.** Worlds carry no format version; markers and `dialogue_tree` were retired with no migration for installed worlds. | Phase 10 onward | `design/CLI_REQUIREMENTS.md:32` |
| 8 | **One table of what each file and folder is.** Reserved names are spread over six requirements; `images/`, `talk/`, `styles/`, `world/commands/` and `actions.rhai` are missing from them. REQ-CF-2 lists three types of the nine, and requires `id` and `title` of files that have neither. | Phases 12, 13 | `design/CONTENT_REQUIREMENTS.md:12`, `:37`; `design/ENGINE_REQUIREMENTS.md:23`, `:72` |
| 9 | **Id grammar:** characters, case and spaces. | Now (the test world) | `design/ENGINE_REQUIREMENTS.md:42` |
| 10 | **Game commands every client needs** (PC Q4). | Phase 6 | `design/PLAYER_COMMANDS.md:107`, `PLAN.md:37` |
| 11 | **Response hints:** cited as `STATES.md` › Responses, which holds no such spec. | Phase 11 | `PLAN.md:93`, `design/CONSOLE_REQUIREMENTS.md:132`, `design/STATES.md:347-355` |
| 12 | **Chapters:** partly settled 2026-12-03: a scoped chapter applies together with the story's, nearer in the cascade (`design/STATES.md` › Chapters), built in 65a620f. Still open: how a chapter is left, and what a root chapter may change mid-game. | Phase 7 | `design/STATES.md:92`, `:155`, `:169` |
| 13 | **Phase 9 formats:** prompt files, style files and how a thing names its style, and the logging design REQ-LLM-8 to 10 constrain. | Phase 9 | REQ-LLM-6; `design/CONSOLE_REQUIREMENTS.md:123` |
| 14 | **Hidden sections:** REQ-ENG-35 knows `When:` and `Unless:`; `## Improvise:` and the card parts need a general rule for sections never shown. | Phases 12, 13 | `design/ENGINE_REQUIREMENTS.md:80` |
| 15 | **Conversations:** how topic lists from several files make one menu; remembering what's been asked. | Phase 13 | REQ-PC-31, REQ-EI-13; EI Conversations Q2 |
| 16 | **Scenes, storylines, arcs, behaviour between turns:** questions only. REQ-ENG-4 still requires plot points, and the README still promises them. | Phase 13 | `design/ENGINE_IMPROVEMENTS.md`; `design/ENGINE_REQUIREMENTS.md:12`; `README.md:14-15` |
| 17 | **Installed worlds with problems:** whether play starts, and what the player sees, since author notes are hidden. CLI exit codes live only in an ideas doc. | Phase 10 | REQ-PC-17; `design/CLI_DESIGN.md:275-288` |
| 18 | **Accessibility:** play on a terminal is always full-screen with mouse capture; there's no line mode a screen-reader user can choose. | Before sharing widely | REQ-CON-22, REQ-CON-70 |
| 19 | **Several authors:** install paths use the first author; edits are "handled by git"; identity is `$USER`. | Later | REQ-CLI-12, 15; REQ-WS-7 |
| 21 | **Built games:** what `package` builds, whether installs keep the Markdown, and what the build carries. Play reads Markdown today. | Phase 10, and principle 11's text move | `design/ENGINE_IMPROVEMENTS.md` › Built games |
| 20 | **Other clients and the API:** no wire format for actions and results, though `PLAYER_COMMANDS.md` promises Godot, Swift and Node clients. Not in `PLAN.md`. | Later | `design/PLAYER_COMMANDS.md:3`, `REQUIREMENTS.md:105` |

Smaller ones, unspecified: the real `game/` folder's format (`design/STATES.md:94`), counts for identical copies (`:235`), one-way doors (`:268`), which types can be found while hidden (`:301`), undo (REQ-ENG-50).

## Uses of `#`

Bruce asked for every meaning of `#` (2026-12-03), to judge whether it carries too much. From the docs and `src/engines/turn.rs` on that day:

| Meaning | Example | Who writes it | Where |
|---|---|---|---|
| A state of this thing | `## When: #open` | author | REQ-ENG-36 |
| The state an action ended in | `## When: #unlock` in a state file, `#unlock #closed` | author | REQ-ENG-39 |
| An action (verb) | `## When: #hit @stick` | author | REQ-ENG-36 |
| A reason a script returned | `## When: #shake #rattles`, `#wrong-key` | author | REQ-ENG-39 |
| A chapter, and its parents | `## When: #after-the-king` | author | REQ-ENG-36, SECTIONS Q2 |
| A free-text topic | `## When: #ask #the-war`, `- The war -> ask #the-war` | author | REQ-PC-32 |
| An engine moment | `#arrive`, `#searched`, `#acted`, `#refused` | engine sets, author matches | REQ-ENG-69, `design/CONTENT_FORMAT.md` |
| A built-in reply's outcome | `#nothing`, `#no-noun`, `#not-here`, `#no-exit`, `#locked`, `#immovable`, `#ambiguous`, `#found`, `#person`, `#carried`, about 30 in all | engine sets, author rewords | REQ-ENG-57, `turn::OUTCOMES` |
| The no-change outcome | `#no-action` | engine | REQ-ENG-39 |
| Obsidian's own tags in prose and `tags:` | `#clue` in a paragraph | author, for search | REQ-CF-30 |
| Proposed: what's been asked | `#asked` | engine would set | REQ-EI Conversations Q2 |

Values now use `@` (`@story.king:dead`), not `#`.

What collides: a state, a chapter, a reason and a topic share one namespace with no prefix, so a state called `flooded` and a chapter called `flooded` match the same heading, and an author's state named like an engine outcome (`locked`, `found`) changes a built-in reply. `validate` catches only the last (REQ-ENG-57). A `#tag` in prose is Obsidian's, while one in a heading is thwarter's, and the same word can be both.

~~Ways to relieve it~~ Settled by Bruce, 2026-12-03: a `validate` warning whenever one name is used as two kinds (REQ-CF-35), and no prefixes unless real worlds keep colliding.

## Inconsistencies

### Contradictions that need a decision or a fix

| # | What | Sides | Lane |
|---|---|---|---|
| 1 | ~~Security~~ (fixed: §7 names the Rhai sandbox as the boundary) said "Thwarter never runs code from a world"; worlds run sandboxed Rhai, and world commands can be Rhai. §7 should name the sandbox as the boundary. | `REQUIREMENTS.md:90`; REQ-ENG-38; REQ-CON-54; `design/SECTIONS.md:88` | commander |
| 2 | ~~Door ids~~ (console examples fixed in 101206f; STATES fixed): `door-<room>-<room>`, sorted, in code and REQ-ENG-47; `door-<from>-<to>-<direction>` in STATES; a third form in the console's examples. | `design/ENGINE_REQUIREMENTS.md:100`, `src/engines/mod.rs:37`; `design/STATES.md:279`; `design/CONSOLE_REQUIREMENTS.md:89` | commander, console |
| 3 | ~~First run~~ (101206f: REQ-CON-34, 35 say planned, not built; PLAN is current): PLAN asks who's writing and plans `/author`; REQ-CON-34 and 35 say no first-run ask and `/author` waits; ARCHITECTURE says both exist; there's no `/author` command. | `PLAN.md:75`; `design/CONSOLE_REQUIREMENTS.md:252-253`; `design/ARCHITECTURE.md:153` | commander, console |
| 4 | ~~`world.toml`~~ (fixed: REQ-CFG-2, REQ-WS-3 and REQ-CF-20 say tool and play settings only) held title, author and start (REQ-CFG-2, REQ-WS-3), or tool settings only (REQ-CF-20, STATES, CLI_DESIGN). | `REQUIREMENTS.md:61`; `design/CONTENT_REQUIREMENTS.md:24` against `:48` | commander |
| 5 | ~~What a bundle may hold~~ (fixed by the coder, 5fdaf1a: REQ-ENG-11 lists all, REQ-ENG-65 points to it): REQ-ENG-11 (states, `chapters/`, `templates/`, nothing else) against REQ-ENG-65 (`objects/`, `npcs/`, `doors/`, and drops `templates/`); neither has `actions.rhai`. | `design/ENGINE_REQUIREMENTS.md:23`, `:72`, `:86` | coder |
| 6 | ~~Where a thing's id comes from~~ (fixed by the coder: REQ-ENG-12 names the `world/` exception) (› Principles, 2). | `design/ENGINE_REQUIREMENTS.md:24`, `:76`; `design/STATES.md:49` | coder, commander |
| 7 | ~~The text guard~~ (fixed: REQ-ENG-58 states the two-or-more-words rule; ENGINE_TEXT has `text(table, key, &args)`): REQ-ENG-58's capital-and-punctuation rule against ENGINE_TEXT's two-or-more-words rule; `text(table, key, &args)` against `text(key, &args)`. | `design/ENGINE_REQUIREMENTS.md:102`, `:104`; `design/ENGINE_TEXT.md:22`, `:63` | coder |
| 8 | Where `thwart.toml` lives (REQ-CFG-1 and CLI_DESIGN fixed to the folder search, as `worlds.rs` reads it; nothing left for the coder): global (REQ-CFG-1) or the current folder (REQ-CLI-21); CLI_DESIGN's `--world` default against REQ-CLI-21's search. | `REQUIREMENTS.md:60`; `design/CLI_REQUIREMENTS.md:11`; `design/CLI_DESIGN.md:232` | commander, coder |
| 9 | ~~Layer order~~ (fixed: REQ-CF-12 has templates): REQ-CF-12 leaves templates out, REQ-ENG-15 has them. | `design/CONTENT_REQUIREMENTS.md:40`; `design/ENGINE_REQUIREMENTS.md:33` | commander |
| 10 | ~~Rewrite is specified twice~~ (101206f: REQ-CON-13 keeps passages, points to REQ-LLM-17 for files) (REQ-CON-13 and REQ-LLM-17) and scheduled twice. | `design/CONSOLE_REQUIREMENTS.md:118`; `design/MODEL_REQUIREMENTS.md:92`; `PLAN.md:64`, `:66` | commander, console |
| 11 | ~~The ARCHITECTURE status table~~ (101206f) said `/remove`, TO WRITE, asked question sets, saved input history and the quick menu's chapter entry aren't built; they are. | `design/ARCHITECTURE.md:142`, `:156-159` | console |
| 12 | ~~Save version~~ (fixed): `thwarter_save: 1` and `2` in the same doc. | `design/ARCHITECTURE.md:105`, `:152` | commander |
| 13 | ~~CLI exit codes~~ (fixed: CLI_DESIGN gives 0, 1 and clap's 2; 3 to 5 an idea) 2 to 5 in CLI_DESIGN; the binary returns success or failure only. | `design/CLI_DESIGN.md:276-281` | commander |
| 14 | ~~TESTING~~ (fixed) said pushes touching only root `*.md` or `design/` skip tests; the hook skips any `.md` outside `src/` and `tests/`. | `TESTING.md:69`; `.githooks/pre-push:24-25` | commander |
| 15 | ~~DECISIONS~~ (fixed: both say another compiled language, such as Go) gave the rejected alternative as "e.g. Go"; REQUIREMENTS calls it a compiled-to-native scripting language. | `design/DECISIONS.md:13`; `REQUIREMENTS.md:77` | commander |

### Retired things still described as live

- Response markers (retired by REQ-CF-17): ~~REQ-CF-23, the CF-17 note, STATES' overlay markers~~ (fixed) and ~~REQ-CON-16~~ (101206f); still live: REQ-CLI-13 at `design/CLI_REQUIREMENTS.md:35` (coder).
- `dialogue_tree`: ~~docs~~ fixed; the fixtures remain for the coder (REQ-EI-12). Was: `design/CONTENT_FORMAT.md:68`, `:542`; `README.md:19`; the fixtures `tests/worlds/sample/npcs/king.md:12` and `guard-captain.md:12` (commander for docs, coder for fixtures with REQ-EI-12).
- ~~CI~~ (fixed: PLAN says it was turned off): `PLAN.md:84` counted it as done; it was removed on 2026-11-25 (commander).
- ~~REQ-CON-19 to 21~~ (fixed: REQ-CFG-4 and PLAN cite REQ-LLM; the console retired them in 101206f): superseded by REQ-LLM-1, 4 and 32 and still cited by REQ-CFG-4 (`REQUIREMENTS.md:70`) and `PLAN.md:68` (commander); the console's own text and its OQ4 (console).

### Stale status, all commander's unless marked

- ~~`REQUIREMENTS.md`~~ (fixed, except reading `../`, unverified): §8's "As of 2026-08-23" status (`:99`, `:101`); P0 "the only phase specified" (`:19`); REQ-CFG-7 still *proposed* (`:73`); "no size or depth limit" four lines above REQ-CFG-10 (`:89`); "`../` loads without complaint" (`:88`); "nothing checks for `id` collisions" (`:108`, and CONTENT_REQUIREMENTS OQ2 at `:72`).
- ~~`CLAUDE.md:89-91`~~ (fixed): "Current state (0.89)" against 0.102.1; "Next" names finished work.
- ~~`design/STATES.md`~~ (fixed; the Engine changes section is gone): "Nothing here is built yet" (`:3`); clocks "don't exist yet" and "not yet reviewed" (`:331`, `:424`) against `:580`; chapters "defined at the world root" (`:24`) against `:169`; a secret-chapters open question that doesn't exist (`:155`); proposed `/state` and `/chapter` commands that are built (`:413`, `:420`); "moves to `[engine]` in Phase 8" (`:302`, `:310`, `:353`); scope commands "still to be designed" (`:319`); `validate` "will check" (`:603-617`); OQ2 answered by the sidebar (`:622`); `player.name` against `player.title` (`:365`, `:371`).
- ~~`design/SECTIONS.md:3`~~ (fixed), and BUGS.md:9's pointer: "Not built" for `@thing:state`, blocks and default replies, all built. `BUGS.md:9` points to the old wording.
- ~~`design/ARCHITECTURE.md` outside the table~~ (fixed: module tree, engine prose, play sketch, save version, writer shapes): Phase 4 future tense (`:54`, `:74`); `PlayAction` variants (`:85`); the loader and engine prose (`:44`, `:50`); `actions` as a list (`:119`); a module tree missing half the modules (`:16-40`).
- ~~`design/CONTENT_FORMAT.md`~~ (fixed): `validate` "should warn" for built warnings (`:41`, `:50`); "What the loader does today" (`:529-537`); three types only (`:7`, `:37`).
- `design/CONTENT_REQUIREMENTS.md`: ~~reserved names and REQ-CF-20~~ fixed; REQ-CF-24 stays *proposed* until Bruce confirms it; REQ-CF-32 now cascades by question (Bruce, 2026-12-05), built in 53f3ba0. Was: REQ-CF-24 and REQ-CF-32 still *proposed* though built (`:58`, `:51`); reserved names missing `questions/`, `styles/`, `world/commands/` and a bundle's folders (`:37`); REQ-CF-20 says `author` for `authors:` (`:48`).
- ~~`design/PLAYER_COMMANDS.md`~~ (fixed): "as of 0.62.1" (`:7`); "queued behind his playtest" though built (`:78`).
- ~~`design/CLI_DESIGN.md`~~ (fixed): "As of 0.62", no `thwart new` (`:9`); `show` as player state (`:32`); `go` not marked *not planned* (`:49`).
- ~~`TESTING.md`~~ (fixed, with the test world's expected output): "over 250 tests" (`:14`); `--regex` listed as missing (`:65`).
- ~~`design/DESIGN.md:5-14`~~ and `PLAN.md:123` (fixed): the index leaves out MODEL_REQUIREMENTS, ENGINE_IMPROVEMENTS and this file. `PLAN.md:123`'s list of where open questions live is short four docs.
- ~~`README.md:3`~~ and the test world in README and CLAUDE.md (fixed, to fed7921): "YAML/JSON metadata". The test world in `README.md:72-86`, `CLAUDE.md` › Project Structure and `TESTING.md:50` goes stale when Bruce commits his rewrite of it.
- ~~`design/DECISIONS.md:3`~~ (fixed: "Oldest first").
- Coder: REQ-ENG-7 refuses renames "until renaming is specified" (`design/ENGINE_REQUIREMENTS.md:15`); REQ-ENG-24 "until reply sections are built" (`:48`); REQ-ENG-36 "not built" for `@thing:state` (`:81`); a pointer to DECISIONS that has nothing there (`:121`); CLI_REQUIREMENTS' scope line (`design/CLI_REQUIREMENTS.md:3`).
- Console: REQ-CON-5, 7, 10, 18, 28 and the narrow-terminal fold wait on built things (`design/CONSOLE_REQUIREMENTS.md:77`, `:107`, `:110`, `:123`, `:204`, `:157`); its intro cites `REQUIREMENTS.md` › 4.6, gone (`:3`, `:5`); OQ5 and OQ6 answered (`:406`, `:407`); the quick menu's `c` "not built" (`:344`).

### Ownership

- MODEL_REQUIREMENTS and ENGINE_IMPROVEMENTS are the commander's but hold console- and coder-built requirements, against "one owner per component" (`REQUIREMENTS.md:45`). ENGINE_IMPROVEMENTS OQ1 asks where agreed sections go; the same answer should cover MODEL_REQUIREMENTS.
- Ids out of order in CLI_REQUIREMENTS, CONTENT_REQUIREMENTS, CONSOLE_REQUIREMENTS and MODEL_REQUIREMENTS. No duplicates or gaps anywhere. Harmless; reorder only with other edits.

## Open questions already answered elsewhere

All closed in their docs on 2026-12-03, except CONSOLE OQ2, which is the console coder's:
- ~~CONTENT_FORMAT's dialogue question, `refuse:`~~ (fixed; multi-word verbs stay "waits on", since they're settled but not built).
- ~~STATES: template chain limit, ambiguity overrides, clocks, the chapter overlay heading, `/state` and `/chapter`, OQ2~~ (fixed).
- ~~SECTIONS: links to any kind; default-reply lists~~ (fixed).
- ~~CONSOLE: OQ4, OQ5, OQ6~~ (101206f); OQ2 partly answered, by principle 6 and REQ-LLM-27, 32.
- ~~REQUIREMENTS §9 and CONTENT_REQUIREMENTS OQ2: `id` checks exist~~ (fixed; the MUST question stays open).

The questions still open, by doc, are in each doc's own Open questions section; the ones blocking the next phases are the Holes above.

## Next steps

1. ~~**Bruce decides** the principles~~ (done 2026-12-03); next, holes 1 to 4, which Phase 7 needs.
2. **Commander cleanup pass:** every commander row above, in one or two commits, striking each through here.
3. **Messages to the coders**, once Bruce has seen this: the coder for contradictions 5 to 8, the retired-marker and stale ENGINE and CLI lines, and the fixtures; the console coder for 2, 3, 10 and 11, its stale lines, and REQ-CON-19 to 21 with the unknown-input log change (REQ-LLM-11).
