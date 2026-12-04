//! A scripted model for tests (REQ-LLM-30): it returns the replies it was
//! given, in order, and keeps every request, so a test never reaches a
//! network or a real model. Invalid replies and failures are scripted the
//! same way: `Ok("not json")`, or `Err` with a timeout.

use super::{ImageModel, ImageRequest, ModelError, Outcome, TextModel, TextRequest};
use std::cell::RefCell;
use std::collections::VecDeque;

/// A text model that answers from a script.
#[derive(Debug, Default)]
pub struct Scripted {
    replies: RefCell<VecDeque<Result<String, ModelError>>>,
    /// Every request made, in order.
    pub requests: RefCell<Vec<TextRequest>>,
}

impl Scripted {
    pub fn new(replies: Vec<Result<String, ModelError>>) -> Self {
        Self { replies: RefCell::new(replies.into()), requests: RefCell::default() }
    }
}

impl TextModel for Scripted {
    fn names(&self) -> (&str, &str) {
        ("fake", "scripted")
    }

    /// The next scripted reply; past the end, a refusal.
    fn call(&self, request: &TextRequest) -> Result<String, ModelError> {
        self.requests.borrow_mut().push(request.clone());
        self.replies.borrow_mut().pop_front().unwrap_or_else(|| Err(ModelError { outcome: Outcome::Refused, detail: "the script has no more replies".into() }))
    }
}

/// An image model that answers from a script.
#[derive(Debug, Default)]
pub struct ScriptedImages {
    replies: RefCell<VecDeque<Result<Vec<u8>, ModelError>>>,
    pub requests: RefCell<Vec<ImageRequest>>,
}

impl ScriptedImages {
    pub fn new(replies: Vec<Result<Vec<u8>, ModelError>>) -> Self {
        Self { replies: RefCell::new(replies.into()), requests: RefCell::default() }
    }
}

impl ImageModel for ScriptedImages {
    fn names(&self) -> (&str, &str) {
        ("fake", "scripted")
    }

    fn draw(&self, request: &ImageRequest) -> Result<Vec<u8>, ModelError> {
        self.requests.borrow_mut().push(request.clone());
        self.replies.borrow_mut().pop_front().unwrap_or_else(|| Err(ModelError { outcome: Outcome::Refused, detail: "the script has no more pictures".into() }))
    }
}
