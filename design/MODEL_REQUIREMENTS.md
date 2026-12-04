# Model requirements

Requirements for connecting thwarter to a language model service, for authors in edit mode and for players in play mode, starting with Ollama on the same machine. RFC 2119 keywords (MUST, SHOULD, MAY) are used as in `REQUIREMENTS.md`. Ids are REQ-LLM-*, stable once written.

Status: draft for Bruce's review, written by the commander on 2026-12-02 from his request that day. Bruce decided: one document for this, owned by the commander; play MAY both voice replies and pick an outcome from an author's list; images draw inline where the terminal can, with a viewer fallback; and the privacy rule covers every log thwarter writes, not only model traffic. He answered its open questions on 2026-12-03: services are set by what they provide, so text and images can come from different services; a finished game's settings say which model features play may use; and images an author places in the story, character cards, scenes, arcs and behaviour between turns go in `design/ENGINE_IMPROVEMENTS.md`. Items marked *proposed* go beyond what he asked. Built so far (0.105.0): the models client, config, the private call log and its test, and the `peek` alias, each marked *Built*; the rest is not built.

This document takes over REQ-CON-19 to 21 (`design/CONSOLE_REQUIREMENTS.md` › Writing helpers). REQ-CON-20 proposed that play never call a model; Bruce's request reverses it. REQ-CON-13 to 18, the four writing helpers and styles, stay in the console's document and use the service, context and privacy rules here. Each requirement is tagged with who builds it: [coder] for the engine, models client and CLI, [console] for the console.

## Summary

An author can ask a model to rewrite a room, write a room from an outline, or draw a picture, and accepts or discards what comes back. A player can meet characters and objects whose words, and sometimes whose choices, come from a model, inside limits the author wrote in the story, and can `/peek` at a picture of where they are. The engine builds a small, explicit context for every call, parses what comes back, and checks it before anything is shown or applied. Models are off until turned on, every feature works without them, and nothing about the story or the person reaches a log.

## Principles

These answer to `REQUIREMENTS.md` › 4. Principles, and every requirement below answers to them.

1. **Files stay the truth.** A model never writes a world file. An author accepts a proposal into a file through the writer (REQ-ENG-7); generated play text lives only in the game (principle 6).
2. **Off works.** Every feature that calls a model has an authored or built-in answer for when models are off, slow or wrong. A world plays start to finish with no model.
3. **The engine decides, or checks.** A model writes words. When it picks an outcome, it picks from a list the author wrote, and the engine checks the pick before applying it.
4. **Tidy context.** What a model sees is built from an allowlist, never a dump of the world: only what the player could know, or, for an author, the thing being worked on and what it sits in.
5. **Private by default.** Story text and personal details go only to the configured service, and never into a log.

## Service and configuration

```toml
# $XDG_CONFIG_HOME/thwarter/config.toml: the services this machine uses
[models]
play = false                  # this player lets games call models

[models.text]
service = "ollama"
endpoint = "http://127.0.0.1:11434"
model = "your-text-model"     # a model you've pulled with `ollama pull`

[models.image]                # optional; drawing and peek need it
service = "ollama"
endpoint = "http://127.0.0.1:11434"
model = "your-image-model"
```

```toml
# world.toml: what the finished game may use in play, packaged with it
[models]
play_text = true              # voice and choose (## Improvise:)
play_images = false           # peek draws new pictures
```

- REQ-LLM-1: Services MUST be set by what they provide, in the person's config (REQ-CFG-4), in a `[models]` table that replaces today's `[helpers]`: `[models.text]` and `[models.image]`, each with its own service, endpoint and model, so pictures can come from a different service than words (Bruce, 2026-12-03). A world MUST NOT set a service, endpoint or model, and MUST NOT carry keys. [coder] *Built* (25c17d3, 0.105.0); an old `[helpers]` table warns.
- REQ-LLM-2: The first service MUST be Ollama, through its HTTP API, for both. The client MUST sit behind one interface per capability, a text call (with a reply schema, REQ-LLM-5) and an image call, so another service is one more implementation, not a change to its callers. The second is likely an image service (Bruce, 2026-12-03); which one isn't chosen. [coder] *Built* for text (25c17d3, 0.105.0): Ollama's `/api/generate` behind the `TextModel` interface, with `ImageModel` defined; the image service waits on REQ-LLM-3.
- REQ-LLM-3: Ollama's image generation is experimental and ran only on macOS when this was written (January 2026 launch). Its endpoint MUST be confirmed against Ollama's own API documentation before it's built, and when the configured service can't make images, drawing and peek MUST say so in one line and change nothing. [coder]
- REQ-LLM-4: Thwarter MUST call no endpoint but the configured ones, and send no telemetry. An endpoint that isn't the loopback address leaves the machine: the console MUST say so, naming the host, and ask once per world before the first call (extends REQ-CON-19). [coder, console]
- REQ-LLM-5: Every text call that thwarter parses MUST ask for a structured reply (Ollama's `format` with a JSON schema) and MUST check what comes back against that schema. A reply that fails gets one retry, then a one-line failure, and the author's or player's fallback (principle 2). [coder] *Built* (25c17d3).
- REQ-LLM-32: A world's `world.toml` `[models]` table holds the game's settings for models in play: `play_text` for voice and choose, `play_images` for peek's new pictures. Both default to false, and packaging carries them with the finished game (REQ-CFG-7). Play calls a model only when the world allows that capability, the player has turned models on (`play = true`) and the player has a service for it. These settings never limit the authoring tools, which follow the author's own config. *Proposed*: image services start as author tools, so `play_images` stays off unless an author turns it on (Bruce, 2026-12-03: images may suit authors better than players). [coder]
- REQ-LLM-6: The instructions thwarter sends with each call are text, like every other sentence it writes: compiled-in defaults in `src/builtins/prompts/`, one file per call kind, which the person MAY override in their config folder. Model replies are the one kind of text REQ-ENG-49 doesn't cover, because no table can hold them. [coder]
- REQ-LLM-7: A call MUST NOT freeze the console. It shows that it's waiting, Esc cancels it, and it times out: *proposed* 15 seconds in play and 120 in edit mode, both settable in `[models]`. A cancelled or timed-out call is a fallback, never an error screen. [console]

## Privacy and logs

Bruce's rule (2026-12-02): results from the model are private, and local logs hold debugging only, with no personal information and no story details. He applied it to every log thwarter writes.

- REQ-LLM-8: No log, trace, crash report or error written to disk MAY contain story or personal content: prompts, model replies, world, room or thing names or ids, world paths, prose, anything the player or author typed past its first word, persona or contact details, or keys. This binds every log thwarter writes, at every trace level (REQ-CFG-1). [coder, console] *Built* (25c17d3 for model calls, 11c3f5b for the unknown-input log).
- REQ-LLM-9: A model call's log line MAY hold only: the time, the call kind (`rewrite`, `outline`, `draw`, `voice`, `choose`, `peek`), the service and model name, the duration, the request and reply sizes in bytes or tokens, the outcome (`ok`, `timeout`, `cancelled`, `invalid-reply`, `refused`, or `http-<status>`), and a random id per session. [coder] *Built* (25c17d3): `models.log`.
- REQ-LLM-10: An error from the service MUST be logged by its class and status only, since a server's error body can echo the prompt. The full error MAY be shown on screen, which is the person's own, but MUST NOT be written anywhere. [coder, console] *Built* (25c17d3).
- REQ-LLM-11: The console's unknown-input log (`$XDG_STATE_HOME/thwarter/unknown-commands.log`) falls under REQ-LLM-8: it keeps the time, mode, kind and the first word typed, and drops the world path, the place and the rest of the line. That still shows which verbs and commands people reach for; it no longer shows what they reached for them with. [console] *Built* (11c3f5b, 0.106.2).
- REQ-LLM-12: To debug a call, `/model last` MUST show the last call's full prompt and reply on screen, held in memory only and gone when the console closes. [console]
- REQ-LLM-13: What the model produced stays on the machine and with its owner: play's generated text only in the game state and its saves (REQ-CFG-6), images only in REQ-LLM-28's caches, and an author's proposals only in memory until accepted. *Proposed*: thwarter creates these files readable by their owner only. [coder]

## What the model sees

- REQ-LLM-14: The engine MUST build each call's context from a fixed list per call kind (below), from the game or world as it is at that moment, with variables filled (`WorldEngine::fill`, REQ-CF-16). Anything not on the list isn't sent. [coder]
- REQ-LLM-15: Play context MUST hold only what the player could know: the room's title and its description as shown now; the titles and states of the things the player can see; what the player holds; the chapter's title; the thing acted on, its description as shown and its `## Improvise:` guidance (REQ-LLM-21); what the player typed; and the last *proposed* 6 exchanges with that thing this game. It MUST NOT hold hidden or faint things not yet found, other rooms, later chapters, script source, frontmatter, other things' guidance, or author comments. [coder]
- REQ-LLM-16: Authoring context MUST hold the thing worked on (its frontmatter, title and body, author comments marked as notes, REQ-CON-17), its area's title and description, the titles of the rooms its exits lead to, the chapter's notes, the style named (REQ-CON-18), and the author's request. [coder]

## Authoring

Each of these is a proposal, never a change: the author sees it, then accepts, edits or discards it (REQ-CON-14), and helpers stay off until the author turns them on for the world (REQ-CON-19).

```
in hallway > /rewrite room shorter, more menace

Rewrite of hallway (your-text-model on this machine):

  You're in a narrow hallway that smells of damp plaster. At its
  far end a doorway gapes onto a larger, darker room.

  ## When: @wallpaper:peeling (unchanged heading)
  The [[wallpaper]] hangs in strips, as if something clawed it.

  [a] accept   [e] edit   [d] discard   [s] show the current text
```

- REQ-LLM-17: **Rewrite a room.** `/rewrite room [request]` MUST propose new prose for the room's description and every section, as one proposal shown against the current text. It MUST keep each heading, ` ```thwarter ` block, `{{ variable }}`, `[[link]]` and author comment exactly (REQ-CON-16), and the console MUST refuse a proposal that changes one. `/rewrite <thing>` does the same for any thing. This is REQ-CON-13's rewrite, applied to a whole file. [console]
- REQ-LLM-18: **Write a room from an outline.** `/outline [room]` MUST turn an outline into a room: the room's body when it holds notes (a `/write` stub the author jotted bullets into), or text typed after the command. The model returns a title, a description and reply sections as structured data (REQ-LLM-5); the console builds the file itself, with the frontmatter it would give `/new room`, so a model never writes frontmatter. [console]
- REQ-LLM-19: An outline's proposal MAY link names the world doesn't define yet (`[[cellar stairs]]`); once accepted, they join the TO WRITE list (REQ-CON-57) like any other. A section heading whose tags name an unknown verb, state or thing MUST be flagged in the proposal before it's accepted. Exits stay the author's: the proposal MAY suggest them in a note, never write them. [console]
- REQ-LLM-20: **Draw.** `/draw [thing] [request]` MUST propose an image of the thing, the room by default, from its description as shown in its current state, the request, and the world's image style (*proposed*: `world/styles/images.md`). Accepted, it's saved in the world (REQ-LLM-28) and linked from the thing's body as a Markdown image, so Obsidian and Hugo show it too (principle 9). Discarded drafts stay in the cache, so asking again with the same request shows the same draft without a new call. [console, coder]

- REQ-LLM-33: **Test an improvisation.** `/improvise test <thing> <line>` MUST play one exchange *proposed* 5 times against the current game state and show the replies together, with the outcome each picked, so an author sees the range before shipping. Nothing it plays is kept. How to rein in a model that invents will come from playtesting (Bruce, 2026-12-03). [console]

## Play

A character or object improvises only where its author wrote an `## Improvise:` section, and only when the world's settings allow it and the player has turned models on (REQ-LLM-32). Otherwise play is exactly as it is today.

````markdown
<!-- npcs/marta.md -->
---
id: marta
title: Marta
type: character
state: wary
---
A broad woman wiping the same mug she's wiped for an hour.

## Improvise: #talk #ask
Marta is tired, wary of strangers, and fond of her late husband's dog.
She knows the cellar floods every spring. She never mentions the key.

## Improvise: #ask @brass-key
```thwarter
choose: [refuses, gives-key]
```
She gives the key only to someone who has asked kindly after the dog.

## When: #ask #refuses
"That's not yours to worry about," she says.

## When: #ask #gives-key
```thwarter
becomes: { this: trusting }
```
She presses a cold brass key into your palm.
````

- REQ-LLM-21: An `## Improvise:` section's heading MUST take tags like a `## When:` heading and match the same way (`design/SECTIONS.md` › The model). Its body is guidance for the model, never shown to a player. Where several match, the most specific one is used, as with reply sections. [coder]
- REQ-LLM-22: **Voice.** When an `## Improvise:` section with no `choose:` matches the action, the engine MUST resolve the turn as it does today, outcome and state changes included, then ask the model to word the reply, giving it the authored reply that matched as the gist. The model's words replace the authored reply's words, and nothing else. [coder]
- REQ-LLM-23: Voice MAY also answer a `talk` or `ask` that no reply section matches, in place of "Marta doesn't know anything about that.", with words only: no state changes, no new things, no exits. [coder]
- REQ-LLM-24: **Choose.** An `## Improvise:` section with a `choose:` list of outcome names MUST let the model pick one, with its words. The engine MUST check that the pick is on the list and that a reply section for it exists (`## When: #ask #gives-key`), then treat it as a script's reason (`design/SECTIONS.md` › Outcomes and replies): that section's ` ```thwarter ` block runs and the model's words replace its text. A pick off the list counts as an invalid reply (REQ-LLM-5). [coder]
- REQ-LLM-25: **Fallback.** With models off, or on a timeout, a cancel or an invalid reply, play MUST answer as if the section weren't there: voice shows the authored reply, and choose takes the first outcome in its list, so the author lists the safe one first. `validate` MUST warn about a `choose:` outcome with no reply section. [coder]
- REQ-LLM-26: Generated words MUST be checked before they're shown: stripped of control characters (REQ-CFG-9), Markdown headings, ` ``` ` blocks, `{{ }}` and `[[ ]]`, and cut at *proposed* 600 characters. Each exchange (what the player typed and what was shown) goes in the game state, so a reload shows the same history and the next call has it (REQ-LLM-15). [coder]

```
in hallway > /peek

  [image drawn inline, or opened in the viewer]
  Saved: ~/.local/state/thwarter/images/3f9c1a2e.png
```

- REQ-LLM-27: **Peek.** `/peek [thing]` MUST show a picture of the room, or of a thing the player can see, as it is now. An image the author accepted for that thing and state MUST be shown without a call. Otherwise, when REQ-LLM-32 allows images in play, it draws one from REQ-LLM-15's context and the world's image style. With no authored image and no drawing allowed, it says so in one line. Peek is a console command, not a story verb, so it never takes a turn or changes state. [console, coder]
- REQ-LLM-34: The bare word `peek` MUST be an alias of `examine` (`src/builtins/verbs.toml`), so "peek hole" reads as players meant it, while `/peek` shows a picture (Bruce, 2026-12-03). [coder] *Built* (25c17d3).

## Images

- REQ-LLM-28: An accepted authored image MUST be saved in the world, *proposed* `images/<id>.png`, or `images/<id>-<state>.png` for a state's version, so it travels with the world when it's packaged (REQ-CFG-7). Drafts and peek images MUST be cached under `$XDG_STATE_HOME/thwarter/images/`, named by a hash of everything that made them (world, thing, state, chapter, style, model and request), so the same moment shows the same picture. [coder]
- REQ-LLM-29: The console MUST draw an image inline in a terminal that supports a graphics protocol (kitty, iTerm2, WezTerm), and otherwise open it in the system's image viewer. Either way it MUST print the file's path. [console]

Peek is the main way a player sees a picture. Images an author places in the story, shown at a moment, a chapter or the start, are `design/ENGINE_IMPROVEMENTS.md` › Images in the story.

## Testing

- REQ-LLM-30: Tests MUST NOT reach a network or a real model. The client's interface (REQ-LLM-2) MUST have a scripted fake that returns set replies, including invalid ones and timeouts, and console transcripts (REQ-CON-9) MUST be able to give canned model replies. [coder, console] *Built* (25c17d3): a scripted fake.
- REQ-LLM-31: A test MUST check REQ-LLM-8: run the model calls and the unknown-input log against a fixture world with distinctive names and prose, then check that none of them appear in any file written outside the world and the saves. [coder] *Built* (25c17d3): `tests/model_privacy.rs`.

## Risks

- **Installed worlds' guidance is someone else's text** sent to the player's model, so it can try to steer the model. The model has no tools, can't touch files, sees only REQ-LLM-15's context, and can only return words and a pick the engine checks (REQ-LLM-24, 26), so the worst it does is say something the author didn't mean.
- **Ollama keeps its own logs**, and with `OLLAMA_DEBUG` set they can hold prompts. Thwarter can't control that; the notice that names the service (REQ-LLM-4, REQ-CON-19) SHOULD say so once.
- **Local models are slow and uneven.** A reply that takes 10 seconds per turn will feel worse than the authored text. REQ-LLM-7's timeout and REQ-LLM-25's fallback keep play moving; voice SHOULD be used where a fresh line is worth the wait.
- **Image generation on Ollama is experimental** and limited to macOS for now (REQ-LLM-3).

## Open questions

1. ~~Does voice stay in voice?~~ Settled 2026-12-03 by Bruce: `/improvise test` (REQ-LLM-33), and mitigations come from playtesting.
2. ~~NPC behaviour between turns~~ Settled 2026-12-03 by Bruce: later, through character cards, scenes and storylines (`design/ENGINE_IMPROVEMENTS.md`).
3. ~~Should play show authored images on its own?~~ Settled 2026-12-03 by Bruce: mainly through `/peek`, and authors MAY also place images in the story, which needs its own constructs and sidebar behaviour (`design/ENGINE_IMPROVEMENTS.md` › Images in the story).
4. ~~Is the first word of an unknown command story detail?~~ Settled 2026-12-03 by Bruce: keep it (REQ-LLM-11).
5. ~~The word `peek`~~ Settled 2026-12-03 by Bruce: both, `/peek` and the alias (REQ-LLM-27, 34).
6. ~~Which hosted service comes second?~~ Settled 2026-12-03 by Bruce: services are set by what they provide (REQ-LLM-1), an image service is likely second, and a finished game's settings say what play may use (REQ-LLM-32).
7. Which image service comes second, and does a hosted service in play need a stronger warning than REQ-LLM-4's, since a player's typing would leave the machine on every turn?
