use judicial_core::{JudicialCore, SystemAction, verdicts::Verdict};

pub struct Router {
    engine: JudicialCore,
}

impl Router {
    pub fn new() -> Self {
        Self {
            engine: JudicialCore::new(),
        }
    }

    pub fn route(&self, action_type: &str, payload: &str, context: &str) {
        let action = SystemAction {
            action_type: action_type.into(),
            payload: payload.into(),
            context: context.into(),
        };

        match self.engine.rule(action) {
            Verdict::Approved => {
                println!("✓ Router: Action approved");
            }

            Verdict::Rejected(reason) => {
                println!("✗ Router: Action rejected");
                println!("   REASON: {}", reason);
            }

            Verdict::RejectedWithSuggestion(reason, suggestion) => {
                println!("✗ Router: Action rejected");
                println!("   REASON: {}", reason);
                println!("   SUGGESTION: {}", suggestion);
            }
        }
    }
}
