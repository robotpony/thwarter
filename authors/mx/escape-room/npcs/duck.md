---
id: duck
title: Rubber duck
type: character
---
A yellow rubber duck with the calm, attentive face of something that has listened to every bug report ever made, and judged none of them out loud.

## Here
A [[duck|rubber duck]] sits on the corner of the desk, watching you debug.

## When: #talk
The duck regards you patiently. You get the feeling you could explain your problem to it, and that this would help.
- The lockbox -> ask @lockbox
- Getting out -> ask #getting-out
- The duck -> ask #duck

## When: #ask @lockbox
The duck says nothing, being a duck. It looks at the lockbox, then at you, then at the lockbox again, the way a teacher looks at a sum on the board.

<!-- `:yes` works around BUGS.md: a true value reads as "yes", so the bare
value tag never matches. Drop `:yes` once that's fixed. -->
## When: #ask @lockbox @story.read-note:yes
The duck read the note over your shoulder, and did not care for "Don't tell the duck". It turns its back on you. Its gaze drifts, very pointedly, to the moon on the third dial.

## When: #ask #getting-out
The duck has been here since the first build. It hasn't left, and doesn't seem to mind. It does glance, briefly, at the desk drawer.

## When: #ask #duck
It's a rubber duck. Programmers explain their bugs to one, and the answer arrives halfway through the explaining. This one has heard a great deal.
