# Engine improvements

Requirements for what the engine can't do yet and has been asked for, gathered in one set so they're reviewed together (Bruce, 2026-12-03). RFC 2119 keywords are used as in `REQUIREMENTS.md`, and ids are REQ-EI-*, stable once written. Each item is tagged with who builds it: [coder] for the engine, [console] for the console, [commander] for the content format.

Status: draft for review with Bruce, written by the commander on 2026-12-03. Images in the story are specified in full, as a first proposal. Character cards have a starting point (REQ-EI-8 to 11). Scenes, storylines and behaviour between turns are concepts with questions, since Bruce wants them outlined before anything is built on them. Everything here is *proposed* unless it names a decision; nothing is built.

It started from the model requirements (`design/MODEL_REQUIREMENTS.md`), whose open questions pointed here: authors placing images in the story, and characters that act on their own.

## Images in the story

Bruce, 2026-12-03: a player sees pictures mainly through `/peek` (REQ-LLM-27), and an author MAY also place pictures in the story, which needs ways to name them, rules for when they show, and sidebar behaviour.

````markdown
<!-- hallway.md -->
---
id: hallway
title: Hallway
type: location
---
![A narrow hallway, wallpaper peeling](images/hallway.png)

You're in a dark hallway. At its far end, a doorway opens into a larger room.

## When: @trapdoor:open
![The trapdoor gaping in the floor](images/trapdoor-open.png)

A square of floorboards has dropped away, leaving a dark [[trapdoor]] in the floor.
````

- REQ-EI-1: A picture MUST be a Markdown image in the body, with alt text: `![A narrow hallway](images/hallway.png)`, so Obsidian and Hugo show it too (principle 9). The path is from the world's root, and pictures live in `images/` (REQ-LLM-28). `validate` MUST warn about a missing file, a file outside the world, and missing alt text. [coder]
- REQ-EI-2: Where a picture sits decides when it shows: [coder]
  - In a thing's description, above its first section, it's the thing's picture, shown by `/peek` and never on its own.
  - In a `## When:` section, it's a story moment, shown when that section is shown, the first time only in a game.
  - In a chapter's file, it's shown on entering the chapter.
  - In `world/index.md`'s body, it's the cover, shown when a game starts.
- REQ-EI-3: The engine MUST hand pictures to clients as their own blocks beside the turn's text, each with its path, alt text and kind (thing, moment, chapter, cover), never as text inside the prose (`render::play_blocks`). Each client decides how to show them. [coder]
- REQ-EI-4: Where pictures can't be drawn (transcripts, scripts, a line-based or plain terminal), a picture MUST show as one line with its alt text, from a text table (REQ-ENG-49): `[Picture: the trapdoor gaping in the floor]`. [coder, console]
- REQ-EI-5: A world MAY turn off automatic pictures in its game settings (`world.toml` `[images] show = "peek"`), and a player MAY in theirs, leaving only `/peek`. Either one turning them off wins. The default is `show = "story"`, REQ-EI-2's rules. [coder, console]
- REQ-EI-6: In play, the sidebar MUST have a PICTURE panel showing the last picture, small where the terminal draws images (REQ-LLM-29) and as its alt text where it doesn't. A key opens it full size, over the output or in the system viewer. `/pictures` lists every picture seen this game, newest first, to open again. [console]

  ```
  PICTURE
    [the trapdoor, small]
    the trapdoor gaping ...  [⌃P open]
  ```

- REQ-EI-7: Pictures travel in a packaged world (REQ-CFG-7). Installing MUST accept only PNG, JPEG and WebP, checked by their content and not their names, and MUST cap each picture's size (*proposed* 5 MB) within REQ-CFG-8's limits on the whole archive. Pictures from installed worlds MUST be decoded with limits on their dimensions, so a hostile file can't exhaust memory. [coder]

## Character cards

The README promises character cards: who a character is, placed in a room or globally. Today a character is a `type: character` file with a few fields (REQ-CF-5) and an unused `dialogue_tree`. A card gathers what an author, the engine and a model need to play the character consistently.

Bruce, 2026-12-03: fixed parts are the starting point, and characters will also need an arc, a way to change over time as the story does, which is still to be worked out (› Storylines and arcs). Players see a card only where the author asks for it, with syntax for that.

````markdown
<!-- npcs/marta.md -->
---
id: marta
title: Marta
type: character
state: wary
---
A broad woman wiping the same mug she's wiped for an hour.

## Voice
Short sentences, dry, never says "please".

## Knows
The cellar floods every spring. Where the brass key is.

## Wants
To be left alone, and for someone to remember her husband's dog.

## Won't
Mention the key to a stranger.

## Card
![Marta behind the bar](images/marta.png)
Marta keeps the Drowned Dog. She's been wiping that mug for an hour.
````

- REQ-EI-8: A character's card MUST start from four parts, each a section in the body: `## Voice`, `## Knows`, `## Wants` and `## Won't`. They're guidance for the author and the model, never shown in play. Every model call about the character gets them (REQ-LLM-15), so `## Improvise:` sections hold only what's particular to one action. [coder, commander]
- REQ-EI-9: The engine MUST keep card sections out of the character's description, as it does `## When:` sections, and `validate` MUST warn about a card heading on anything that isn't a character. [coder]
- REQ-EI-10: A card part MAY differ by state or chapter, like any section: a state file (`marta/trusting.md`) with its own `## Knows` replaces the base file's while Marta is trusting. This is how a card changes today; the arc that moves a character from state to state is still open (› Storylines and arcs). [coder]
- REQ-EI-11: Players MUST see a card only when its author writes a `## Card` section: the prose and picture a player is shown. With none, the character has no card in play. *Proposed*: the card shows in a PEOPLE part of the sidebar once the player has met the character (talked to or examined them), and `/card <name>` shows it in the output. [coder, console]

Questions for review:
1. ~~Fixed headings or free guidance?~~ Settled 2026-12-03 by Bruce: fixed parts to start, with an arc to come.
2. ~~Shown to players?~~ Settled 2026-12-03 by Bruce: only where the author asks, with syntax (REQ-EI-11). Still open: is `## Card` the right syntax, and is "once met" the right time to show it?
3. ~~Does `dialogue_tree` go?~~ Settled 2026-12-03 by Bruce: yes, replaced by talk topics across files (› Conversations).

## Conversations

Bruce, 2026-12-03: `dialogue_tree` is retired. A conversation is talk topics (REQ-PC-31, 32) written as Markdown sections, spread over several files so an author can work on it in chunks: defaults, base responses, then by chapter, by quest, and so on. One file per character won't hold a real story. YAML is for configuration, not writing (principles 10 and 11).

```
npcs/templates/townsfolk.md   defaults every townsperson shares
npcs/captain/
  index.md ......................... card, and base responses
  friendly.md ...................... what changes once he's friendly
  chapters/after-the-king.md ....... what he says in chapter 2
  talk/the-seal.md ................. one quest's conversation
```

- REQ-EI-12: A conversation MUST be written as `## When: #talk` and `## When: #ask` sections with topic lists, in Markdown files with frontmatter. There is no separate dialogue format, and `dialogue_tree` is removed from the character model and the parser (REQ-CF-5). [coder]
- REQ-EI-13: A character's conversation MAY be spread across files, all read together: defaults from a template it inherits, the base in its own file, its current state, the current chapter's overlay, and its topic files that apply. When more than one answers the same action, the most specific wins: a topic file over a chapter overlay over a state over the base over the template. [coder]
- REQ-EI-14: *Proposed*: a character's bundle MAY hold a `talk/` folder of topic files, each a group of conversation sections with frontmatter saying when the whole file applies (a chapter, a storyline once they exist, or tags as in a heading), so a quest's conversation reads as one piece. [commander, coder]
- REQ-EI-15: `/inspect <character>` MUST list the character's conversation files and which topics each answers, and a reply's source MUST be findable, so an author can tell which chunk said what (principle 2). [console]

Questions for review:
1. Is `talk/` the right name and place, and can objects and rooms have topic files too (a radio, a gossiping room)?
2. Should the engine remember what's been asked, so a section can be headed `## When: #ask #the-king #asked` for the second time? Today that needs a state or a value set by a block.
3. When a chapter overlay and a quest's topic file both answer, is "topic file wins" right, or should the author be able to say?

## Scenes

Concept: a scene is a short, local stretch of the story: a place, a cast, what starts it, what ends it, and what may happen in it. Chapters already change the whole world; a scene would change one room for a while, such as an argument in the kitchen that ends when someone leaves. Characters improvise within the scene's limits.

Questions for review:
1. Is a scene its own file (`scenes/<id>.md`), or a state of a room, which the states model already has?
2. What starts and ends one: a tag condition like a `## When:` heading, a clock, a player's action, or all three?
3. Can scenes overlap, or is there one at a time per room?

## Storylines and arcs

The README promises plot points (inflection points and decisions) and narrative arcs (long-running themes). `NarrativeEngine` holds both as data, with prerequisite checks and nothing behind them (`design/ARCHITECTURE.md`). Chapters, values and `## When:` tags have since covered much of what plot points were for.

Questions for review:
1. What does a storyline add that chapters and values don't: several stories running at once, each with its own progress?
2. Should a storyline be a file listing its beats, each beat a tag condition, so the sidebar can show how far along each one is?
3. Do the old plot point and arc models go, replaced by whatever this becomes (recorded in `CHANGELOG.md` › Removed)?
4. Characters need arcs too (Bruce, 2026-12-03): a character changes over time as the story does. Is a character's arc a storyline of its own, moving the character through its states (REQ-EI-10), or part of the story's storylines?

## Behaviour between turns

Bruce, 2026-12-03: later, built on cards, scenes and storylines. Concept: a character with wants, in a scene, MAY act when a clock moves (REQ-ENG-66), choosing from an author's list the way `choose:` does (REQ-LLM-24), with an authored default when models are off. Specified once the three above are agreed.

## Endings

Bruce, 2026-12-03: how a game ends needs development. It MUST be state-based, and it needs clear examples before anything is built. No world is large enough yet to show what the built-ins or defaults should be, so none are specified.

Sketches to test against a real world, not decisions:

**The player's state.** The player is a character (`world/player.md`), so it can be a bundle with states. A state that ends the game says so, and its prose is the ending.

```
world/player/
  index.md
  escaped.md ........ ends: won
  drowned.md ........ ends: lost
```

````markdown
<!-- world/player/escaped.md -->
---
inherits: index
ends: won
---
You haul yourself out into grey morning light. The house is behind you.
````

The cellar door's reply moves the player there: ` ```thwarter ` `becomes: { player: escaped }`.

**A thing's state.** A clock moves the flood to `flooded` after 40 turns; its state file ends the game only while the player is in the cellar, through a section that matches the room (`## When: @cellar`) and carries `ends: drowned`.

**The story's state.** A storyline (› Storylines and arcs) reaching its last beat ends the game, so a long story's ending sits with the storyline it closes.

Questions for development:
1. Which states may end a game: any thing's, or only the player's and the story's?
2. Is `won` and `lost` the right split, or is an ending just a name, with the author deciding what it means?
3. What does play offer after an ending: restart, load, quit, a list of endings found?
4. Does the score (`game.score`) belong to endings, and can anything an author writes set it?
5. Are endings found remembered across games, in the player's state folder?

## Built games

Bruce, 2026-12-03: games are built and bundled for play, so play's speed rests on the build's output, not on the Markdown an author writes (principle 11). Today `thwart package` archives the world's files as they are (REQ-CFG-7), and play reads Markdown on every load.

Questions for review:
1. What does a build produce: the same files checked and with every inherited value resolved, or a single compiled file the engine loads directly?
2. Does an installed game keep its Markdown, so a player can read or mod it, or only the build?
3. Does the build carry the game's settings (`world.toml`'s `[models]`, REQ-LLM-32; `[images]`, REQ-EI-5) and its format version (`design/GAPS.md` › Holes, 7)?
4. Do authors play the build or the source while writing? *Proposed*: the source, as today, so edits show at once; the build is for packages.

## Open questions

1. Once Bruce agrees a section, does it stay here as the engine improvements set, or move into `design/ENGINE_REQUIREMENTS.md` and `design/CONTENT_REQUIREMENTS.md` under their owners, keeping its ids?
