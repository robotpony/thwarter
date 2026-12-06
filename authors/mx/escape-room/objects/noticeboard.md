---
id: noticeboard
title: Noticeboard
type: object
object_type: sign
weight: immovable
---
A cork noticeboard headed NOTES FOR AUTHORS, covered in index cards:

- The note under the desk was *faint* (`visibility: faint`), so only `search` finds it. See `objects/sticky-note.md`.
- Reading it set a value, `story.read-note`, and the duck's answer about the lockbox is a section headed `## When: #ask @lockbox @story.read-note`.
- The sign changed state when the sticker came off, and its sentence in the room is its own `## Here` section, so the room's file never mentions it.
- The three dials share one template (`templates/dial/`), and the lockbox checks them with a short Rhai script (`objects/lockbox/actions.rhai`).
- The EXIT door is the built-in `locked-door`, with `vars: { key: brass-key }`.
- The voice overhead is a clock: `world/cleanup/`, one state per warning.
- This world's prose follows a style, `world/styles/wry-adventure.md`.

## Here
A [[noticeboard]] hangs by the kettle, headed NOTES FOR AUTHORS.
