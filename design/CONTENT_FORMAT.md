# Content File Format

This is the single source of truth for how world content is written. `README.md` and `design/ARCHITECTURE.md` link here rather than repeating field lists; if they ever disagree with this document, this document wins.

## Summary

Every content file is a Markdown file with YAML frontmatter at the top (Hugo-standard), followed by a body of plain prose. The frontmatter's `type` field decides how the rest of the file is interpreted: a thing is a `location`, `character`, `object` or `door`, and the world's other files are `world`, `story`, `author`, `questions` and `command` (`design/CONTENT_REQUIREMENTS.md` › REQ-CF-2).

```
---
id: castle/courtyard
title: Castle Courtyard
type: location
connections:
  north: castle/great-hall
  south: forest/path
characters: [guard-captain]
objects: [fountain, stone-bench]
---

You stand in the grand courtyard of an ancient castle. Tall stone walls
rise around you, covered in ivy and weathered by countless storms.
```

The body is the entity's description, used as-is. There is no separate H1 title in the body; `title` lives in frontmatter so it isn't duplicated or allowed to drift from it.

## Why frontmatter-first

This repo's first pass put frontmatter at the *end* of the file. That matched neither the README's own example (which showed frontmatter-first) nor common Hugo/Jekyll convention, and it meant the shipped parser, which only recognized frontmatter opening the file, could never read the shipped sample content. Frontmatter-first removes that mismatch and matches what most contributors will already expect from a "Hugo-style" tool.

## Fields common to every type

| Field | Required | Meaning |
|---|---|---|
| `id` | yes | Stable identifier. By convention, matches the file's path relative to the world root, without extension (`castle/courtyard`, `npcs/king` → `king`, see note below). The loader allows any path; `thwart validate` warns when a location's `id` isn't its path. |
| `title` | yes | Human-readable name. |
| `type` | yes | `location`, `character`, `object` or `door`. |

## Keys, order and file locations

Keys are lowercase and case-sensitive. The loader ignores a key it doesn't know, so `Inventory:` is dropped rather than read as `inventory:`; `thwart validate` warns about a key that differs only in case from a known one. Objects may carry any extra keys (see `type: object`), so only the case check applies to them.

When a tool writes a file, it writes the keys in the order of this document's tables: `id`, `title`, `type`, then the type's own fields in table order, then any extra keys in the order they already had. Editing a file keeps its existing order; only a key being added is placed by this rule.

A new entity's file goes where its `id` says:
- a location at `<id>.md` from the world root (`castle/gate` → `castle/gate.md`)
- a character at `npcs/<id>.md`, whatever its `character_type`
- an object at `objects/<id>.md`

Existing files can live anywhere in the world; the loader finds them by walking the directory and keeps track of which file each `id` came from. An `id` must be unique within its type; a location and an object may share one, and `thwart validate` warns when they do, since the console's `go <name>` can't tell them apart. These defaults match the test world (decided by the commander, 2026-11-23; Bruce may change them).

## `type: location`

| Field | Required | Meaning |
|---|---|---|
| `coordinates` | no | `[x, y, z]`. Optional; only needed if you want coordinate-based distance or a coordinate-driven map layout. |
| `connections` | no | Map of direction name to target location `id`. Direction names are free text (`north`, `up`, `through the hedge`), not a closed set. |
| `characters` | no | List of character `id`s present by default. |
| `objects` | no | List of object `id`s present by default. |

## `type: character`

| Field | Required | Meaning |
|---|---|---|
| `character_type` | no, defaults to `npc` | `npc`, `player`, `villain`, or `hero`. |
| `default_location` | no | Location `id` the character starts at. |
| `attributes` | no | Map of name to integer, e.g. `health: 80`. |
| `inventory` | no | List of object `id`s the character starts carrying. |
| `relationships` | no | List of single-key maps, other character `id` to a free-text relationship label: `- king: loyal`. |

## `type: object`

Object content is far more varied than location or character content (compare a sword to a stream), so only a few fields are fixed. Everything else is preserved and handed to whatever engine code cares, rather than forced into a rigid schema.

| Field | Required | Meaning |
|---|---|---|
| `object_type` | yes | Free text: `weapon`, `container`, `environmental`, `furniture`, etc. Not a closed enum. |
| `category` | no | Free text, finer-grained than `object_type`. |
| `weight` | no | Free text by convention (`light`, `heavy`, `immovable`), not a unit. |
| `value` | no | Free text; sample content mixes numbers (`1000`) and descriptions (`priceless`, `unknown`). |
| `objects` | no | List of object `id`s this object holds, such as photos on a wall (REQ-CF-31). |
| `holds` | no | The word play uses for what this object holds: `on` (the default) or `in`, as in "Coins (in the chest)". |
| `pushable` | no | `true` lets `push` and `pull <thing> <direction>` move it into the next room, the player with it (`design/PLAYER_COMMANDS.md` › REQ-PC-30). |
| `actions` | no | Map of action name to its mechanics (`becomes:`, `sets:`, `chapter:`, `requires:`). The text a player reads is in the body, in a `## When: #wield` reply section, never here. See › Adding a verb to an object, and `design/SECTIONS.md`. |
| anything else | no | Preserved verbatim (e.g. `properties`, `stats`, `effects`, `contents`, `security` in the sample world). Not validated. |

## Example: a room with objects and states

A dark study you light with a lamp. Pulling down a portrait reveals a safe. The room, the portrait and the safe each have states, and the room's text follows the portrait's state. Every file below was checked against 0.94.0 with `thwart validate` and `thwart play` (2026-11-25).

```
world/index.md                   # start: study
study/                           # the room is a bundle: it has states
  index.md                       # what every state shares; starts dark
  dark.md
  lit.md                         # adds an exit north
  objects/                       # local things: they belong to this room
    lamp.md                      # one file: no states
    portrait/                    # a bundle: hanging, then fallen
      index.md
      hanging.md
      fallen.md
    safe/                        # a bundle: hidden, then revealed
      index.md
      hidden.md
      revealed.md
objects/                         # global things
  desk.md                        # holds the letter
  letter.md
closet.md, hallway.md            # the rooms next door
```

The room names its objects and its starting state. Its `## When: @portrait:fallen` section is a description section: while the portrait is fallen, the line is added to whichever state's description applies.

```markdown
<!-- study/index.md -->
---
id: study
title: Study
type: location
state: dark
connections:
  east: hallway
objects: [desk, lamp, portrait, safe]
---
A narrow study that smells of pipe smoke and old paper.

## When: @portrait:fallen
A pale square on the wallpaper marks where the portrait hung.
```

Each state file replaces the description. Frontmatter in a state file merges over the index, so `lit` keeps the east exit and adds one to the north.

```markdown
<!-- study/dark.md -->
---
inherits: index
---
It's too dark to make out more than shapes. Something brass glints on the desk.
```

```markdown
<!-- study/lit.md -->
---
inherits: index
connections:
  north: closet
---
Lamplight shows a narrow study, a writing desk against one wall, and a low
door to the north you hadn't noticed.
```

The lamp is one file with no states of its own. Its action changes the room's state, and its `## When: #light` section is the reply the player reads.

```markdown
<!-- study/objects/lamp.md -->
---
id: lamp
title: Oil lamp
type: object
object_type: light
actions:
  light: { becomes: { study: lit } }
---
A brass oil lamp, its wick trimmed short.

## When: #light
The wick catches. Warm light spreads across the room.
```

The portrait's action changes two things at once: the portrait falls and the safe is revealed. The reply sits in `fallen.md`, because a reply goes where the thing ends up (`design/SECTIONS.md` › Outcomes and replies).

```markdown
<!-- study/objects/portrait/index.md -->
---
id: portrait
title: Portrait
type: object
object_type: furniture
weight: immovable
state: hanging
actions:
  pull: { becomes: { portrait: fallen, safe: revealed } }
---
A portrait of a stern woman in grey.
```

```markdown
<!-- study/objects/portrait/hanging.md -->
---
inherits: index
---
A portrait of a stern woman in grey. The frame sits a little crooked.
```

```markdown
<!-- study/objects/portrait/fallen.md -->
---
inherits: index
---
The portrait lies face down on the floor.

## When: #pull
The frame comes away in your hands and crashes to the floor.
```

The safe's states differ only in `visibility:` (`design/STATES.md` › Hidden things), so they need no prose. Both take the index's description.

```markdown
<!-- study/objects/safe/index.md -->
---
id: safe
title: Wall safe
type: object
object_type: container
weight: immovable
state: hidden
---
A small steel safe set into the wall, with a brass dial.
```

```markdown
<!-- study/objects/safe/hidden.md -->
---
inherits: index
visibility: hidden
---
```

```markdown
<!-- study/objects/safe/revealed.md -->
---
inherits: index
visibility: visible
---
```

The desk is a global object that holds the letter, and `holds: in` makes play say "in the writing desk" rather than "on" it.

```markdown
<!-- objects/desk.md -->
---
id: desk
title: Writing desk
type: object
object_type: furniture
weight: immovable
holds: in
objects: [letter]
---
A walnut writing desk with one shallow drawer.
```

```markdown
<!-- objects/letter.md -->
---
id: letter
title: Folded letter
type: object
object_type: paper
---
"The safe opens on her birthday," it says, in a cramped hand.
```

Playing it:

```
It's too dark to make out more than shapes. Something brass glints on the desk.

You see a writing desk, an oil lamp, and a portrait.
There's a folded letter in the writing desk.

You can go east.
> n
You can't go north from here.
> light lamp
The wick catches. Warm light spreads across the room.
> pull portrait
The frame comes away in your hands and crashes to the floor.
> look
Lamplight shows a narrow study, a writing desk against one wall, and a low
door to the north you hadn't noticed.

A pale square on the wallpaper marks where the portrait hung.

You see a writing desk, an oil lamp, a portrait, and a wall safe.
There's a folded letter in the writing desk.

You can go north or east.
```

Some things the example doesn't do:
- Darkness here is only prose. The dark room still lists its objects, and nothing stops the player from taking things in the dark. To hide them, give each object a state with `visibility: faint` or `hidden`.
- Lighting the lamp changes the study wherever the lamp is, even if the player has carried it into the hallway. Only `requires:` limits an action today, and it can't test where the lamp is.
- `look in desk` doesn't parse yet, since it waits on multi-word verbs (`PLAN.md` › Phase 6). `x desk` lists what it holds.
- `thwart show study` lists the safe while it's still hidden, because `show` is the author's view.

## Adding a verb to an object

A thing gains a verb when one of its files uses the verb: in a `## When: #verb` heading, as a key under `actions:`, or as a function in its script. There's no list of verbs to register. Once any thing in the world has a verb, in any state or chapter, the parser knows the word everywhere: a bare `read` asks "What do you want to read?", and `read wind` says "There's no wind here." (`design/PLAYER_COMMANDS.md` › REQ-PC-4, REQ-PC-14).

Start with the simplest form that does the job:

| You want | Write | Example |
|---|---|---|
| A reply, with nothing changing | A `## When: #verb` section | `read letter` |
| A reply, and something changes | `actions:` in frontmatter, plus a reply section | `spin safe` |
| A different reply when used with something | `@thing` in the heading | `knock safe with lamp` |
| Logic that YAML can't express | A Rhai function named after the verb | `shake safe` |
| Other words for the verb | `[verbs]` in `world.toml` | `twist` for `spin` |

Here is the safe from the example above, with four verbs added. Every file was checked against 0.94.0 (2026-11-25).

**A reply only.** A section is a whole verb. The letter answers `read` and nothing changes:

```markdown
<!-- objects/letter.md -->
---
id: letter
title: Folded letter
type: object
object_type: paper
---
"The safe opens on her birthday," it says, in a cramped hand.

## When: #read
The ink is smudged, but one word is clear: "June".
```

**A verb that changes something.** Its mechanics go under `actions:`, and each takes `becomes:` (set states), `sets:` (set values), `chapter:` (move the story) and `requires:` (`{ has: <id> }`, something the player must hold). The words never go in frontmatter. They go in reply sections, and the reply goes where the thing ends up, so the reply for a successful spin is in `unlocked.md`.

````markdown
<!-- study/objects/safe/index.md -->
---
id: safe
title: Wall safe
type: object
object_type: container
weight: immovable
state: hidden
actions:
  spin: { requires: { has: letter }, becomes: { safe: unlocked } }
---
A small steel safe set into the wall, with a brass dial.

```rhai
fn shake(safe, turn) {
    if safe.state == "unlocked" { return "empty"; }
    "rattles"
}
```

## When: #knock @lamp
The lamp rings against the steel.

## When: #knock
It sounds hollow.

## When: #refused
The dial spins freely. You'd need the combination.

## When: #shake #rattles
Something small slides around inside.

## When: #shake #empty
Nothing moves.
````

```markdown
<!-- study/objects/safe/unlocked.md -->
---
inherits: index
visibility: visible
---
The safe door hangs open.

## When: #spin
You turn the dial to six, then back to one. The door swings open.

## When: #acted
The door is already open.
```

Two built-in replies cover the cases with no reply of the author's. Each can be reworded on the thing with a section named for its tag:
- `## When: #refused` replaces "Not yet: you can't spin the wall safe.", shown when `requires:` fails.
- `## When: #acted` replaces "You spin the wall safe. Something changes.", shown when the action runs but no reply matches, such as spinning a safe that's already open.

**Used with something.** `knock safe with lamp` adds the lamp to the turn, so `## When: #knock @lamp` matches. Every section whose tags all hold is shown, in file order, so `#knock` shows too. Write the general reply so it reads well after the specific one.

**A script.** When the answer depends on something YAML can't test, write a Rhai function named after the verb (a hyphen becomes an underscore). It returns a state (`become("open")`) or a reason, and a reply section names the reason: `## When: #shake #rattles`. A script never returns text. Put it in a ` ```rhai ` block above the first `## When:` heading, or in a bundle's `actions.rhai`. The script rules are in `design/SECTIONS.md` › Scripts.

**Other words.** `world.toml` maps more words onto a verb, for the whole world:

```toml
[verbs]
twist = "spin"
```

Playing it, after lighting the lamp and pulling the portrait:

```
> read
What do you want to read?
> read letter
The ink is smudged, but one word is clear: "June".
> spin safe
The dial spins freely. You'd need the combination.
> knock safe
It sounds hollow.
> take lamp
You take the oil lamp.
> knock safe with lamp
The lamp rings against the steel. It sounds hollow.
> shake safe
Something small slides around inside.
> take letter
You take the folded letter.
> twist safe
You turn the dial to six, then back to one. The door swings open.
> spin safe
The door is already open.
> shake safe
Nothing moves.
```

Limits today:
- A verb is one word. `turn on` and `look under` wait on multi-word verbs (`PLAN.md` › Phase 6).
- A world's verb can't replace a built-in (`take`, `go`, `look` and the rest, `design/PLAYER_COMMANDS.md`) for one thing. A `## When: #take` section rewords the built-in reply but doesn't change what happens. `refuse: true` is settled for that and not built yet (`design/PLAYER_COMMANDS.md` › Open question 3). `search <thing>` is the exception, and goes to the thing's own action.
- `#refused` and `#acted` can't name the verb, so a thing with two verbs that can be refused gives both the same refusal (`BUGS.md`).
- A ` ```rhai ` block below a `## When:` heading is ignored without a warning (`BUGS.md`).
- Before it's revealed, a hidden thing still answers a verb without `requires:` if the player names it exactly (`design/STATES.md` › Hidden things). Here, `knock safe` works before the portrait falls, and `spin safe` doesn't.

## `type: questions`

A question set tells the console what to ask when an author makes a thing with `/new` or `/add`, the way Claude Code asks a question with options (Bruce, 2026-11-24; REQ-CF-32). It's a file of its own, not frontmatter in a template.

```markdown
---
type: questions
---
## Where does it start?
- Loose, it can be taken (default)
- Hanging on a wall, pulled free -> recipe fixed-until pull
- On something here -> ask thing, then move into it

## What is it called?
- Lantern (default)
- Brass lantern -> set title Brass lantern
- Something else -> set title
```

- **Which set.** The file's name says what it sets up: the new thing's id, its template, or its kind, tried in that order. `questions/lantern.md` is asked when making a thing called `lantern` or one from a `lantern` template, `questions/object.md` for any object without a set of its own, `questions/door.md` for `/add door`. There's no `for:` key, since the name already says it, the way a template's name does. A set can exist before any thing or template of its name does.
- **Where sets live.** A `questions/` folder is reserved, like `templates/`: it can sit in any scope, and the loader reads its files as question sets, never as things. A set is looked up from the new thing's folder out to the world's root, then in the engine's built-ins (`src/builtins/questions/`, compiled in). Sets of the same name cascade by question (Bruce, 2026-12-05): a nearer set's `## Where does it start?` replaces a farther set's question with that heading, in its place, and a heading only the nearer set has is asked after the others. A world can change one built-in question without copying the rest. Not built yet: today the nearest whole file wins. How a world drops a built-in question is still open.
- **Questions.** Each `##` heading is one question, asked in order. Prose under a heading is a hint shown with it.
- **What it acts on.** A set is always about the thing being made, and every construct acts on that thing, so a set names no ids: `set title` sets the new thing's title, the way `this` means the thing in a script.
- **Options.** Each list item is one option. `(default)` marks what Esc takes; with none, the first option is the default. An option's text is what the author sees. After `->` (or `→`) comes what it does, one of four constructs:
  - `set <key> <value>` sets a key to the value written in (`- Brass lantern (default) -> set title Brass lantern`); `set <key>` alone asks the author to type it.
  - `recipe <name> <args>` runs a recipe (below).
  - `ask thing` picks a thing here.
  - `ask value <name> <default>` asks for a value, offering the default. An option with no `->` changes nothing.
- **Recipes** are shorthand for console commands (`/state`, `/set … in <state>`, `/action`), and the console prints the commands an answer stood for. The four built-ins are `fixed-until`, `locked-with`, `switch` and `container`. Their exact forms are the console's (`design/CONSOLE_REQUIREMENTS.md`).
- `validate` warns about an option with an unknown construct and more than one `(default)` under a question. A set whose name matches nothing yet isn't a warning, since it may be waiting for its thing.

## `type: command`

Agreed by Bruce, 2026-11-24. A command file describes one console command: its name, how it's called and its help. The `/` menu, `/help` and usage replies all read it, and what the command does at run time is the console's (`design/CONSOLE_REQUIREMENTS.md` › Command registry, REQ-CON-50 to 56). A world can add its own commands, as lists of existing ones:

```markdown
---
type: command
name: stock
aliases: [st]
about: put a thing in a room and open its card
args: "{thing} {room}"
modes: [edit]
changes: true
run:
  - /add {thing} {room}
  - /edit object {thing}
---
Puts a thing in a room and opens its card to write.

    /stock desk bedroom
```

- **Fields.** `name` is what follows the `/`, and the file is named after it (`world/commands/stock.md`). `aliases` are other names for it. `about` is the one-line summary the `/` menu and `/help`'s list show. `args` names its parameters the way the `/` menu shows them, `{required}` and `[{optional}]`. `modes` lists `edit`, `play` or both. `changes` says whether it writes to the world. A built-in has `handler` (its Rust handler's name), and a world command has `run`. The body is the help that `/help <name>` shows.
- **Where commands live.** Built-ins are compiled in from `src/builtins/commands/`. A world's are in `world/commands/`, which is reserved like `questions/`, so its files are never read as things. The person's `config.toml` can add aliases to a command, reword its `about` or hide it, but it can't add a command.
- **World commands.** `run` is a list of console commands with the `{param}` slots from `args`, run in order as if the author typed them. A world command MAY instead have `script`, a Rhai script, which can read the world and run console commands, and has the world scripts' limits: no files, no network (Bruce, 2026-11-24). A world command works only in edit mode, for the world's authors (`design/CONTENT_REQUIREMENTS.md` › REQ-WS-7 to 9), and it can't do more than they could by typing. The console's REQ-CON-54 lists the commands it may not run. A world command named like a built-in is a load warning, and the built-in wins.
- `validate` warns about a world command whose `run` names an unknown command, uses a slot `args` doesn't have, or has a `handler`.

## Time: `after:`, `at:` and game time

Built in 0.93.0 and 0.94.0 (REQ-ENG-66 to 69); the design is `design/STATES.md` › Clocks.

| Key | Where | Meaning |
|---|---|---|
| `after: { turns: 20, becomes: stale }` | A state's frontmatter | 20 turns after the thing enters this state, it moves to `stale`. `turns: 15-25` picks a point in the range with the game's seed. |
| `at: { turn: 50, becomes: ringing }` | A thing's frontmatter | At turn 50 the thing moves to `ringing`, whatever its state, once. |
| `at: { time: "12:00", becomes: ringing }` | A thing's frontmatter | The same at that time each day, when the world sets game time. |
| `start_time: "08:00"`, `minutes_per_turn: 5` | `world/index.md` | Game time, giving `game.time` and `game.day` from the turn count. Without them, a world has turns only. |

A clock change is silent unless the new state has a `## When: #arrive` section (`#arrive #<state>` outside the state's own file), which shows after that turn's reply when the player can see the thing or it's world-wide. A bundle in `world/` other than `index.md`, `story.md`, `player.md` and `styles/` is a world-wide thing of its own `type:`, with its folder's name as its id: `world/weather/` is `weather`, and a heading tests it with `## When: @weather:rain`. `validate` warns about a malformed `after:` or `at:`.

## How play words a room: `[play]` in `world.toml`

Play writes rooms and the inventory as plain sentences, each from a template in `world.toml`'s `[play]` table (REQ-ENG-43). A world MAY change any of them. The full list, with each default, is `src/builtins/text/play.toml`; copy a line from there into a world's `[play]` to reword it.

| Key | Default | Used for |
|---|---|---|
| `show_room_names` | `false` | The room's name above its description |
| `objects` | `You see {list}.` | What's here, scenery left out |
| `character`, `characters` | `{list} is here.`, `{list} are here.` | Who's here, right after the description |
| `held` | `There's {list}.` | What things hold: "There's an old photo on the walls." |
| `exits` | `You can go {or}.` | The ways out |
| `door_exit` | `{direction} through {door}` | One way out through a door: "down through an iron door" |
| `no_exits` | `There's no way out.` | A room with no exits |
| `see_through` | `Through the {door} you can see the {room}.` | A door you can see through |
| `no_description` | `(no description yet)` | A room with no prose |
| `inventory`, `empty_inventory` | `You have {list}.`, `You aren't carrying anything.` | The inventory |
| `serial_comma` | `true` | "a, b, and c" rather than "a, b and c" |

`{list}` joins with "and", `{or}` with "or", and both work in any template. An unknown key, or a value of the wrong kind, is a warning.

The built-in replies ("Take what?", "The chest won't budge.") are `world.toml`'s `[engine]` table in the same shape, with each default in `src/builtins/text/engine.toml`. `[engine]` rewords a reply across the whole world. To reword it for one thing, room or chapter, write a `## When:` section headed with the reply's outcome tags instead (`design/SECTIONS.md` › Rewording a built-in reply).

A world adds its own words for verbs in `world.toml`'s `[verbs]` table, `alias = "verb"` (`yank = "pull"`), on top of the built-in aliases in `src/builtins/verbs.toml` (`l`, `x`, `get`, `i` and the rest). `validate` warns about an alias that is a direction or a built-in verb, or whose verb nothing knows (`design/PLAYER_COMMANDS.md` › REQ-PC-6).

## What the loader does

How the loader sorts a world's files into things, bundles, states, chapters, overlays, areas and `world/` files is `design/ENGINE_REQUIREMENTS.md` › REQ-ENG-10; what it builds today is `design/ARCHITECTURE.md`'s status table. A file that fails to parse is collected as an error, never an abort, and `thwart validate` reports it with every other problem and warning.

## What's still open

- **Objects without cards are scenery.** A location's `objects: [...]` or a character's `inventory: [...]` can name an object `id` with no file. That's allowed: the object is scenery with a name only, and the console creates its card the first time an author edits it (`design/CONTENT_REQUIREMENTS.md` › REQ-CF-8). Tools should label it "no card", not report it as missing. A card created this way starts with `object_type: scenery`, a `title` made from the id in sentence case (`stone-bench` → "Stone bench"), and an empty body (decided by the commander, 2026-11-23).
- **Conversations** are being designed as talk topics in Markdown sections spread across files; `dialogue_tree` is retired (`design/ENGINE_IMPROVEMENTS.md` › Conversations).
