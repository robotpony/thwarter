---
title: Dial
type: object
object_type: dial
template: true
state: quill
---
A brass dial with four symbols round its edge: a cog, a star, a moon and a quill.

```rhai
// Turning a dial moves it to the next symbol, round and round.
fn turn(dial, turn) {
    if dial.state == "cog" { return become("star"); }
    if dial.state == "star" { return become("moon"); }
    if dial.state == "moon" { return become("quill"); }
    become("cog")
}
```

## When: #cog
A brass dial with four symbols round its edge: a cog, a star, a moon and a quill. It points at the cog.

## When: #star
A brass dial with four symbols round its edge: a cog, a star, a moon and a quill. It points at the star.

## When: #moon
A brass dial with four symbols round its edge: a cog, a star, a moon and a quill. It points at the moon.

## When: #quill
A brass dial with four symbols round its edge: a cog, a star, a moon and a quill. It points at the quill.

## When: #turn #cog
Click. The cog.

## When: #turn #star
Click. The star.

## When: #turn #moon
Click. The moon.

## When: #turn #quill
Click. The quill, which looks like it would rather be writing something.
