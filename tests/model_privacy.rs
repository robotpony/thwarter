//! REQ-LLM-31: model calls MUST NOT write story or personal content
//! anywhere (REQ-LLM-8 to 10). Runs calls whose prompts, replies and
//! errors carry a fixture world's names, prose and path, through the real
//! call log under a throwaway `XDG_STATE_HOME`, then checks no file
//! written there holds any of them.
//!
//! The console's unknown-input log (REQ-LLM-11) has its own check, a unit
//! test in `src/console/session.rs` on the same fixture world, since the log
//! lives on `Console`.

use std::path::Path;
use std::time::Duration;
use thwarter::llm::{ask, fake::Scripted, log::FileLog, CallKind, ModelError, Outcome, TextRequest};

const WORLD: &str = "tests/worlds/here";

/// Words from the fixture world that must never reach a log.
const SECRETS: &[&str] = &["Here World", "tests/worlds/here", "parlour", "Parlour", "torn ear", "trapdoor", "wallpaper", "story.cat", "Somewhere, a cat is purring"];

fn files_under(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn model_calls_leave_no_story_or_personal_content_on_disk() {
    let state = tempfile::tempdir().unwrap();
    // This test binary is its own process, so the variable is its own.
    std::env::set_var("XDG_STATE_HOME", state.path());
    let mut log = FileLog::open();

    let room = std::fs::read_to_string(Path::new(WORLD).join("parlour.md")).unwrap();
    let cat = std::fs::read_to_string(Path::new(WORLD).join("npcs/cat.md")).unwrap();
    let schema = serde_json::json!({ "type": "object", "required": ["text"], "properties": { "text": { "type": "string" } } });
    let request = |kind, prompt: String| TextRequest { kind, system: format!("You are writing {} for Here World.", WORLD), prompt, schema: schema.clone(), timeout: Duration::from_secs(1) };
    let echo = |outcome| Err(ModelError { outcome, detail: format!("could not handle: {}", room) });

    let model = Scripted::new(vec![
        Ok(format!("{{\"text\":\"{}\"}}", "The parlour, rewritten, where a cat with a torn ear sleeps.")),
        Ok("The wallpaper peels; not JSON".into()),
        Ok("{\"wrong\":\"trapdoor\"}".into()),
        echo(Outcome::Http(500)),
        echo(Outcome::Timeout),
        echo(Outcome::Refused),
    ]);
    assert!(ask(&model, &request(CallKind::Rewrite, room.clone()), &mut log).is_ok());
    assert_eq!(ask(&model, &request(CallKind::Voice, cat.clone()), &mut log).unwrap_err().outcome, Outcome::InvalidReply);
    for kind in [CallKind::Choose, CallKind::Outline, CallKind::Peek] {
        assert!(ask(&model, &request(kind, cat.clone()), &mut log).is_err());
    }

    let mut files = Vec::new();
    files_under(state.path(), &mut files);
    assert!(!files.is_empty(), "the call log was written");
    let mut lines = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        lines += text.lines().count();
        for secret in SECRETS {
            assert!(!text.contains(secret), "{} holds `{}`:\n{}", file.display(), secret, text);
        }
    }
    assert_eq!(lines, 6, "one line a call attempt");
}
