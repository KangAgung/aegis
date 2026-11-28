use std::sync::Arc;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    #[expect(dead_code, reason = "not yet implemented")]
    pub config: Arc<Config>,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        Self {
            config: Arc::new(config),
        }
    }
}
