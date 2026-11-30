use axum::{extract::Json, http, response::IntoResponse, response::Response};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

pub mod blink;
pub mod wind2seed;

#[derive(Deserialize)]
#[serde(tag = "operation")]
pub enum UnifiedPayload {
    #[serde(rename = "wind2seed")]
    Wind2Seed(wind2seed::Payload),
    #[serde(rename = "blink2seed")]
    Blink2Seed(blink::Payload),
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum UnifiedResponse {
    Wind2Seed(Vec<crate::ffi::OgWindFinderOutput>),
    Blink2Seed(Vec<crate::ffi::ScoredOgBlinkFinderOutput>),
    Error(String),
}

pub type RouteHandler = Arc<dyn Fn(Json<UnifiedPayload>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send>> + Send + Sync>;

pub struct RouteRegistry {
    handlers: HashMap<String, RouteHandler>,
}

impl RouteRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            handlers: HashMap::new(),
        };
        registry.register_routes();
        registry
    }

    fn register_routes(&mut self) {
        self.handlers.insert(
            "wind2seed".to_string(),
            Arc::new(|payload| Box::pin(wind2seed::handle(payload))),
        );
        self.handlers.insert(
            "blink2seed".to_string(),
            Arc::new(|payload| Box::pin(blink::handle(payload))),
        );
    }

    pub fn get_handler(&self, operation: &str) -> Option<&RouteHandler> {
        self.handlers.get(operation)
    }
}

impl Default for RouteRegistry {
    fn default() -> Self {
        Self::new()
    }
}