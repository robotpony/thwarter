//! The model call log (REQ-LLM-8 to 10). A line holds only the time, the
//! call kind, the service and model, the duration, the request and reply
//! sizes, the outcome and a random id for the session: never a prompt, a
//! reply, a name from the world, a path, or an error's text. `LogLine`
//! has no field that could hold any of those, so the rule is kept by
//! construction, and `tests/model_privacy.rs` checks it (REQ-LLM-31).

use super::{CallKind, Outcome};
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

/// One call, as the log keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct LogLine {
    pub kind: CallKind,
    /// From the person's own config: `ollama`, `llama3.2`.
    pub service: String,
    pub model: String,
    pub duration: Duration,
    pub request_bytes: usize,
    pub reply_bytes: usize,
    pub outcome: Outcome,
}

impl LogLine {
    /// The line as written: `time kind service model ms in out outcome
    /// session`, space-separated `key=value`s.
    pub fn format(&self, time: &str, session: &str) -> String {
        format!(
            "time={} kind={} service={} model={} ms={} in={} out={} outcome={} session={}",
            time,
            self.kind.as_str(),
            token(&self.service),
            token(&self.model),
            self.duration.as_millis(),
            self.request_bytes,
            self.reply_bytes,
            self.outcome.as_str(),
            session
        )
    }
}

/// A config value as one log word: letters, digits and `.-_:/` only, so
/// nothing in it can start a new line or pass for another field.
fn token(text: &str) -> String {
    let t: String = text.chars().filter(|c| c.is_ascii_alphanumeric() || ".-_:/".contains(*c)).take(64).collect();
    if t.is_empty() {
        "-".to_string()
    } else {
        t
    }
}

/// Where a call's line goes.
pub trait CallLog {
    fn record(&mut self, line: &LogLine);
}

/// Lines kept in memory, for tests.
#[derive(Debug, Default)]
pub struct MemoryLog {
    pub lines: Vec<LogLine>,
}

impl CallLog for MemoryLog {
    fn record(&mut self, line: &LogLine) {
        self.lines.push(line.clone());
    }
}

/// `$XDG_STATE_HOME/thwarter/models.log`, appended to. A line that can't
/// be written is dropped: logging never stops a call.
#[derive(Debug, Clone)]
pub struct FileLog {
    path: Option<PathBuf>,
}

impl FileLog {
    /// The log at its usual place, or nowhere if there's no state folder.
    pub fn open() -> Self {
        Self { path: crate::settings::state_dir().map(|d| d.join("models.log")) }
    }

    pub fn at(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }
}

impl CallLog for FileLog {
    fn record(&mut self, line: &LogLine) {
        let Some(path) = &self.path else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let time = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{}", line.format(&time, session()));
        }
    }
}

/// A random id for this run, so one session's lines can be told apart
/// without saying whose they are.
pub fn session() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| uuid::Uuid::new_v4().simple().to_string()[..12].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_holds_only_its_fields() {
        let line = LogLine {
            kind: CallKind::Voice,
            service: "ollama".into(),
            model: "llama3.2\nkind=forged".into(),
            duration: Duration::from_millis(1234),
            request_bytes: 10,
            reply_bytes: 20,
            outcome: Outcome::Http(500),
        };
        assert_eq!(line.format("T", "abc"), "time=T kind=voice service=ollama model=llama3.2kindforged ms=1234 in=10 out=20 outcome=http-500 session=abc");
    }
}
