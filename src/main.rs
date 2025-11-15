use judicial_core::{JudicialCore, SystemAction, verdicts::Verdict};
use serde_json::json;

fn main() {
    let engine = JudicialCore::new();

    let action = SystemAction {
        action_type: "DATA_READ".into(),
        payload: "SELECT * FROM users".into(),
        context: "admin".into(),
    };

    match engine.rule(action) {
        Verdict::Approved => {
            println!("✓ Action approved and executed.");
        }

        Verdict::Rejected(reason) => {
            println!("✗ Action rejected.\nREASON: {}", reason);

            let response = json!({
                "decision": "Rejected",
                "reason": reason
            });

            println!("{}", response);
        }

        Verdict::RejectedWithSuggestion(reason, suggestion) => {
            println!("✗ Action rejected.\nREASON: {}\nSUGGESTION: {}", reason, suggestion);

            let response = json!({
                "decision": "RejectedWithSuggestion",
                "reason": reason,
                "suggestion": suggestion
            });

            println!("{}", response);
        }
    }
}
