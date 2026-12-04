//! Model services (`design/MODEL_REQUIREMENTS.md`): the person's
//! `[models]` settings, one interface per capability (a text call and an
//! image call, REQ-LLM-2), Ollama as the first service, a scripted fake
//! for tests (REQ-LLM-30), checked replies (REQ-LLM-5) and a call log that
//! never holds story or personal content (REQ-LLM-8 to 10).
//!
//! ```toml
//! [models]
//! play = false        # the player's switch for models in play
//! timeout_play = 15   # seconds
//! timeout_edit = 120
//!
//! [models.text]
//! service = "ollama"
//! endpoint = "http://127.0.0.1:11434"
//! model = "llama3.2"
//!
//! [models.image]
//! service = "ollama"
//! model = "x/flux2-klein"
//! ```
//!
//! Nothing here calls a model on its own: callers (the console's rewrite,
//! play's voice) build a request and pass it to `ask`.

pub mod fake;
pub mod log;
pub mod ollama;
pub mod schema;

use std::time::{Duration, Instant};

/// The services thwarter can call.
pub const SERVICES: &[&str] = &["ollama"];

/// Where Ollama listens unless the person says otherwise.
pub const OLLAMA_ENDPOINT: &str = "http://127.0.0.1:11434";

/// One capability's service: which, where, and which model.
#[derive(Debug, Clone, PartialEq)]
pub struct Service {
    pub service: String,
    pub endpoint: String,
    pub model: String,
    /// A key, for a service that needs one. Never logged or shown.
    pub key: Option<String>,
}

impl Service {
    /// Whether calls stay on this machine (REQ-LLM-4): the endpoint's
    /// host is `localhost` or a loopback address.
    pub fn is_local(&self) -> bool {
        host_of(&self.endpoint).is_some_and(|h| h == "localhost" || h.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback()))
    }

    /// The endpoint's host, for the console to name before a call leaves
    /// the machine (REQ-LLM-4).
    pub fn host(&self) -> Option<String> {
        host_of(&self.endpoint)
    }
}

/// `http://user@host:port/path` → `host`; `[::1]` → `::1`.
pub fn host_of(endpoint: &str) -> Option<String> {
    let rest = endpoint.split_once("://").map_or(endpoint, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host = if let Some(v6) = authority.strip_prefix('[') {
        v6.split(']').next()?
    } else {
        authority.split(':').next()?
    };
    (!host.is_empty()).then(|| host.to_lowercase())
}

/// The person's `[models]` settings (REQ-LLM-1, 7, 32).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelsConfig {
    pub text: Option<Service>,
    pub image: Option<Service>,
    /// The player has turned models on for play (REQ-LLM-32).
    pub play: bool,
    pub timeout_play: Duration,
    pub timeout_edit: Duration,
}

impl Default for ModelsConfig {
    fn default() -> Self {
        Self { text: None, image: None, play: false, timeout_play: Duration::from_secs(15), timeout_edit: Duration::from_secs(120) }
    }
}

impl ModelsConfig {
    /// Read from the personal config's table. A `[helpers]` table, which
    /// `[models]` replaced, a service thwarter doesn't know, a capability
    /// without a model, and a key it doesn't know are warnings; what's
    /// wrong is left out.
    pub fn from_config(config: &toml::Table, warnings: &mut Vec<String>) -> Self {
        let mut out = Self::default();
        if config.contains_key("helpers") {
            warnings.push("`[helpers]` is replaced by `[models]`, with `[models.text]` and `[models.image]`; it isn't read".to_string());
        }
        let Some(models) = config.get("models") else { return out };
        let Some(models) = models.as_table() else {
            warnings.push("`models` must be a table, `[models]`".to_string());
            return out;
        };
        for (key, value) in models {
            match key.as_str() {
                "text" => out.text = service(key, value, warnings),
                "image" => out.image = service(key, value, warnings),
                "play" => match value.as_bool() {
                    Some(b) => out.play = b,
                    None => warnings.push("`[models]` `play` must be true or false".to_string()),
                },
                "timeout_play" | "timeout_edit" => match value.as_integer().filter(|n| *n > 0) {
                    Some(n) => {
                        let d = Duration::from_secs(n as u64);
                        if key == "timeout_play" {
                            out.timeout_play = d;
                        } else {
                            out.timeout_edit = d;
                        }
                    }
                    None => warnings.push(format!("`[models]` `{}` must be a number of seconds above 0", key)),
                },
                other => warnings.push(format!("`[models]` has no setting `{}`", other)),
            }
        }
        out
    }
}

fn service(capability: &str, value: &toml::Value, warnings: &mut Vec<String>) -> Option<Service> {
    let Some(table) = value.as_table() else {
        warnings.push(format!("`[models.{}]` must be a table", capability));
        return None;
    };
    let get = |k: &str| table.get(k).and_then(|v| v.as_str()).map(str::trim).filter(|v| !v.is_empty()).map(String::from);
    for key in table.keys() {
        if !["service", "endpoint", "model", "key"].contains(&key.as_str()) {
            warnings.push(format!("`[models.{}]` has no setting `{}`", capability, key));
        }
    }
    let name = get("service").unwrap_or_else(|| "ollama".to_string());
    if !SERVICES.contains(&name.as_str()) {
        warnings.push(format!("`[models.{}]` names the service `{}`, which thwarter can't call; it knows {}", capability, name, SERVICES.join(", ")));
        return None;
    }
    let Some(model) = get("model") else {
        warnings.push(format!("`[models.{}]` names no `model`, so it's off", capability));
        return None;
    };
    Some(Service { endpoint: get("endpoint").unwrap_or_else(|| OLLAMA_ENDPOINT.to_string()), service: name, model, key: get("key") })
}

/// What a call is for, as its log line names it (REQ-LLM-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    Rewrite,
    Outline,
    Draw,
    Voice,
    Choose,
    Peek,
}

impl CallKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CallKind::Rewrite => "rewrite",
            CallKind::Outline => "outline",
            CallKind::Draw => "draw",
            CallKind::Voice => "voice",
            CallKind::Choose => "choose",
            CallKind::Peek => "peek",
        }
    }
}

/// How a call ended (REQ-LLM-9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Ok,
    Timeout,
    Cancelled,
    InvalidReply,
    /// The service couldn't be reached, or won't do this.
    Refused,
    Http(u16),
}

impl Outcome {
    pub fn as_str(&self) -> String {
        match self {
            Outcome::Ok => "ok".into(),
            Outcome::Timeout => "timeout".into(),
            Outcome::Cancelled => "cancelled".into(),
            Outcome::InvalidReply => "invalid-reply".into(),
            Outcome::Refused => "refused".into(),
            Outcome::Http(code) => format!("http-{}", code),
        }
    }
}

/// A failed call. `detail` is for the screen only, since a service's
/// error can echo the prompt: it MUST NOT be written anywhere (REQ-LLM-10).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelError {
    pub outcome: Outcome,
    pub detail: String,
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.outcome.as_str(), self.detail)
    }
}

/// A text call: instructions, the prompt, and the JSON schema the reply
/// must meet (REQ-LLM-5).
#[derive(Debug, Clone, PartialEq)]
pub struct TextRequest {
    pub kind: CallKind,
    pub system: String,
    pub prompt: String,
    pub schema: serde_json::Value,
    pub timeout: Duration,
}

/// An image call.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageRequest {
    pub kind: CallKind,
    pub prompt: String,
    pub timeout: Duration,
}

/// A service that writes text. `call` returns the reply as the service
/// gave it, which `ask` parses and checks.
pub trait TextModel {
    /// The service's and model's names, for the log.
    fn names(&self) -> (&str, &str);
    fn call(&self, request: &TextRequest) -> Result<String, ModelError>;
}

/// A service that makes pictures, as image bytes.
pub trait ImageModel {
    fn names(&self) -> (&str, &str);
    fn draw(&self, request: &ImageRequest) -> Result<Vec<u8>, ModelError>;
}

/// The text model a service setting names.
pub fn text_model(service: &Service) -> Option<Box<dyn TextModel>> {
    match service.service.as_str() {
        "ollama" => Some(Box::new(ollama::Ollama::new(service.clone()))),
        _ => None,
    }
}

/// The image model a service setting names. `None` for Ollama until its
/// image endpoint is confirmed against its own documentation (REQ-LLM-3),
/// so drawing and peek say they can't, in one line, and change nothing.
pub fn image_model(service: &Service) -> Option<Box<dyn ImageModel>> {
    let _ = service;
    None
}

/// Ask `model` for a structured reply (REQ-LLM-5): the reply must parse
/// as JSON and meet the request's schema, or it's asked once more, then
/// it fails as `invalid-reply`. Each attempt is one log line (REQ-LLM-9).
pub fn ask(model: &dyn TextModel, request: &TextRequest, log: &mut dyn log::CallLog) -> Result<serde_json::Value, ModelError> {
    let mut last = None;
    for _ in 0..2 {
        let started = Instant::now();
        let reply = model.call(request);
        let (outcome, size, value) = match &reply {
            Ok(text) => match serde_json::from_str::<serde_json::Value>(text) {
                Ok(v) if schema::conforms(&v, &request.schema) => (Outcome::Ok, text.len(), Some(v)),
                _ => (Outcome::InvalidReply, text.len(), None),
            },
            Err(e) => (e.outcome.clone(), 0, None),
        };
        let (service, name) = model.names();
        log.record(&log::LogLine {
            kind: request.kind,
            service: service.to_string(),
            model: name.to_string(),
            duration: started.elapsed(),
            request_bytes: request.system.len() + request.prompt.len(),
            reply_bytes: size,
            outcome: outcome.clone(),
        });
        match (value, reply) {
            (Some(v), _) => return Ok(v),
            (None, Err(e)) => return Err(e),
            (None, Ok(_)) => last = Some(ModelError { outcome: Outcome::InvalidReply, detail: "the reply didn't match what was asked for".to_string() }),
        }
    }
    Err(last.expect("two attempts"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_settings_read_and_warn() {
        let table: toml::Table = "[helpers]\nservice = \"x\"\n[models]\nplay = true\ntimeout_play = 5\ncolour = 1\n[models.text]\nmodel = \"llama3.2\"\n[models.image]\nservice = \"magic\"\nmodel = \"m\"\n".parse().unwrap();
        let mut warnings = Vec::new();
        let c = ModelsConfig::from_config(&table, &mut warnings);
        assert!(c.play);
        assert_eq!(c.timeout_play, Duration::from_secs(5));
        assert_eq!(c.timeout_edit, Duration::from_secs(120));
        let text = c.text.unwrap();
        assert_eq!((text.service.as_str(), text.endpoint.as_str(), text.model.as_str()), ("ollama", OLLAMA_ENDPOINT, "llama3.2"));
        assert!(text.is_local());
        assert!(c.image.is_none());
        assert_eq!(warnings.len(), 3, "{:?}", warnings);
        assert!(warnings[0].contains("`[helpers]` is replaced"));
    }

    #[test]
    fn local_endpoints_are_loopback_only() {
        let s = |e: &str| Service { service: "ollama".into(), endpoint: e.into(), model: "m".into(), key: None };
        assert!(s("http://localhost:11434").is_local());
        assert!(s("http://127.0.0.1:11434/").is_local());
        assert!(s("http://[::1]:11434").is_local());
        assert!(!s("https://models.example.com/v1").is_local());
        assert!(!s("http://127.0.0.1.example.com").is_local());
        assert_eq!(s("http://user@gpu-box:11434").host().as_deref(), Some("gpu-box"));
    }

    #[test]
    fn ask_checks_the_reply_and_retries_once() {
        let schema = serde_json::json!({ "type": "object", "required": ["text"], "properties": { "text": { "type": "string" } } });
        let request = TextRequest { kind: CallKind::Rewrite, system: "s".into(), prompt: "p".into(), schema, timeout: Duration::from_secs(1) };
        let mut log = log::MemoryLog::default();
        let model = fake::Scripted::new(vec![Ok("not json".into()), Ok("{\"text\":\"Hello.\"}".into())]);
        assert_eq!(ask(&model, &request, &mut log).unwrap()["text"], "Hello.");
        let model = fake::Scripted::new(vec![Ok("{\"text\":3}".into()), Ok("{}".into())]);
        assert_eq!(ask(&model, &request, &mut log).unwrap_err().outcome, Outcome::InvalidReply);
        let model = fake::Scripted::new(vec![Err(ModelError { outcome: Outcome::Timeout, detail: "slow".into() })]);
        assert_eq!(ask(&model, &request, &mut log).unwrap_err().outcome, Outcome::Timeout);
        let outcomes: Vec<String> = log.lines.iter().map(|l| l.outcome.as_str()).collect();
        assert_eq!(outcomes, ["invalid-reply", "ok", "invalid-reply", "invalid-reply", "timeout"]);
    }
}
