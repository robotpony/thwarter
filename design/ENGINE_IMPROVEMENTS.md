# Engine improvements

Requirements for what the engine can't do yet and has been asked for, gathered in one set so they're reviewed together (Bruce, 2026-12-03). RFC 2119 keywords are used as in `REQUIREMENTS.md`, and ids are REQ-EI-*, stable once written. Each item is tagged with who builds it: [coder] for the engine, [console] for the console, [commander] for the content format.

Status: draft for review with Bruce, written by the commander on 2026-12-03. Images in the story are specified in full, as a first proposal. Character cards, scenes, storylines and behaviour between turns are concepts with questions, since Bruce wants them outlined before anything is built on them. Everything here is *proposed* unless it names a decision; nothing is built.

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

The README promises character cards: who a character is, placed in a room or globally. Today a character is a `type: character` file with a few fields (REQ-CF-5) and an opaque `dialogue_tree`. A card would gather what an author, the engine and a model need to play the character consistently.

Concept: a card is the character's file, and its parts are prose in the body (principle 8): how they talk, what they know, what they want, what they won't do. `## Improvise:` sections (REQ-LLM-21) then hold only what's particular to an action, and a model always gets the card. Behaviour between turns (below) reads the card's wants.

Questions for review:
1. Are the parts fixed headings (`## Voice`, `## Knows`, `## Wants`, `## Won't`), or one guidance section the author writes freely?
2. Is a card shown to players at all, like a portrait and a line in the sidebar once met, or only to authors and the model?
3. Does `dialogue_tree` go, now that `talk` topics and `## Improvise:` cover dialogue (REQ-PC-31, 32)?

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

## Behaviour between turns

Bruce, 2026-12-03: later, built on cards, scenes and storylines. Concept: a character with wants, in a scene, MAY act when a clock moves (REQ-ENG-66), choosing from an author's list the way `choose:` does (REQ-LLM-24), with an authored default when models are off. Specified once the three above are agreed.

## Open questions

1. Once Bruce agrees a section, does it stay here as the engine improvements set, or move into `design/ENGINE_REQUIREMENTS.md` and `design/CONTENT_REQUIREMENTS.md` under their owners, keeping its ids?
