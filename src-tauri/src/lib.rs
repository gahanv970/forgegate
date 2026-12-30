//! Core module for ForgeGate Tauri application.

mod llm;
mod splitter;
mod scanner;
mod models;
mod storage;

/// Returns "orchestrator-core ready" — verified IPC command
pub fn ping() -> &'static str {
    "orchestrator-core ready"
}

/// Generate a prompt queue for a project by splitting a goal into atomic PromptCards
#[tauri::command]
pub async fn generate_prompt_queue(
    project_id: String,
    goal: String,
    project_context: String,
) -> Result<Vec<crate::models::PromptCard>, String> {
    // Load the model config from disk
    let config = crate::storage::load_model_config()
        .map_err(|e| format!("Failed to load model config: {}", e))?;

    // Build the user prompt with context
    let user_prompt = format!(
        "Project ID: {}\nProject Context: {}\n\nGoal: {}",
        project_id, project_context, goal
    );

    // Build the system prompt that enforces the Anti-Mega-Prompt rules
    let system_prompt = r#"You are a prompt splitter. Split complex goals into atomic, non-overlapping prompt cards.

Rules:
- Each card must be one atomic vertical slice (do one thing, do it well)
- Max 3-5 files in allowed_paths
- Explicit forbidden_paths
- Concrete, testable acceptance_criteria
- Single runnable verify_command
- Return ONLY a valid JSON array of PromptCard objects - no prose, no explanations
- Do not wrap JSON in markdown code fences

PromptCard schema:
- id: string (e.g. "P01")
- title: string
- objective: string
- allowed_paths: Vec<string> (max 3-5 entries)
- forbidden_paths: Vec<string>
- acceptance_criteria: Vec<string>
- verify_command: string
- status: "Pending""#;

    splitter::split_goal(&config, system_prompt, &user_prompt).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ping_returns_correct_value() {
        assert_eq!(ping(), "orchestrator-core ready");
    }
}