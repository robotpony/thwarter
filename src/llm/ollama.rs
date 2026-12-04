//! Ollama, through its HTTP API (REQ-LLM-2): `POST <endpoint>/api/generate`
//! with the model, the instructions as `system`, the prompt, `stream:
//! false`, and the reply's JSON schema as `format`, so the model is held
//! to it (REQ-LLM-5). The reply's `response` is the model's text.

use super::{ModelError, Outcome, Service, TextModel, TextRequest};
use serde_json::{json, Value};

pub struct Ollama {
    service: Service,
}

impl Ollama {
    pub fn new(service: Service) -> Self {
        Self { service }
    }
}

/// The request body for one text call.
pub fn request_body(model: &str, request: &TextRequest) -> Value {
    json!({
        "model": model,
        "system": request.system,
        "prompt": request.prompt,
        "stream": false,
        "format": request.schema,
    })
}

/// The model's text from a reply body.
pub fn reply_text(body: &Value) -> Result<String, ModelError> {
    body.get("response")
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| ModelError { outcome: Outcome::InvalidReply, detail: "Ollama's reply has no `response`".into() })
}

impl TextModel for Ollama {
    fn names(&self) -> (&str, &str) {
        (&self.service.service, &self.service.model)
    }

    fn call(&self, request: &TextRequest) -> Result<String, ModelError> {
        let url = format!("{}/api/generate", self.service.endpoint.trim_end_matches('/'));
        let agent = ureq::AgentBuilder::new().timeout(request.timeout).build();
        let mut call = agent.post(&url);
        if let Some(key) = &self.service.key {
            call = call.set("Authorization", &format!("Bearer {}", key));
        }
        match call.send_json(request_body(&self.service.model, request)) {
            Ok(response) => {
                let body: Value = response.into_json().map_err(|e| ModelError { outcome: Outcome::InvalidReply, detail: e.to_string() })?;
                reply_text(&body)
            }
            // The body can echo the prompt, so it's only ever shown, never
            // written (REQ-LLM-10).
            Err(ureq::Error::Status(code, response)) => Err(ModelError { outcome: Outcome::Http(code), detail: response.into_string().unwrap_or_default() }),
            Err(ureq::Error::Transport(t)) => {
                let detail = t.to_string();
                let timed_out = detail.contains("timed out") || detail.contains("Timeout");
                Err(ModelError { outcome: if timed_out { Outcome::Timeout } else { Outcome::Refused }, detail })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::CallKind;
    use std::time::Duration;

    #[test]
    fn the_request_holds_the_schema_and_the_reply_its_text() {
        let schema = json!({ "type": "object" });
        let request = TextRequest { kind: CallKind::Choose, system: "Pick one.".into(), prompt: "flee or fight".into(), schema: schema.clone(), timeout: Duration::from_secs(1) };
        let body = request_body("llama3.2", &request);
        assert_eq!(body["model"], "llama3.2");
        assert_eq!(body["stream"], false);
        assert_eq!(body["format"], schema);
        assert_eq!(reply_text(&json!({ "response": "{\"choice\":\"flee\"}", "done": true })).unwrap(), "{\"choice\":\"flee\"}");
        assert_eq!(reply_text(&json!({ "error": "x" })).unwrap_err().outcome, Outcome::InvalidReply);
    }
}
