// Opens when its three dials show the code: cog, star, moon. The code is
// spread over the sticky note, the sign and the duck.

fn open(box, turn) {
    if box.state == "unlocked" { return "no-action"; }
    let code = #{ "dial-1": "cog", "dial-2": "star", "dial-3": "moon" };
    for thing in box.held {
        if thing.id in code && code[thing.id] != thing.state { return "wrong-code"; }
    }
    [become("unlocked"), change("brass-key", "loose")]
}
