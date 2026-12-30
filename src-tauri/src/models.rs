use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Represents a single project entry in the registry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectEntry {
    /// Unique identifier for the project (e.g. "proj-001")
    pub id: String,
    /// Human-readable project name
    pub name: String,
    /// Filesystem path to the project
    pub path: String,
    /// Current status of the project
    pub status: ProjectStatus,
    /// Associated prompt stack name
    pub stack: String,
    /// Timestamp of the last commit
    pub last_commit: Option<String>,
    /// Gaps or open items identified in the project
    pub gaps: Vec<String>,
}

/// Project status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProjectStatus {
    Active,
    Paused,
    Completed,
}

impl Default for ProjectStatus {
    fn default() -> Self {
        ProjectStatus::Active
    }
}

/// Represents a single prompt card in the queue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptCard {
    /// Prompt identifier (e.g. "P01", "P02")
    pub id: String,
    /// Title/description of the prompt
    pub title: String,
    /// Objective/goal of the prompt
    pub objective: String,
    /// Paths that are allowed for this prompt to access
    pub allowed_paths: Vec<String>,
    /// Paths that are forbidden for this prompt
    pub forbidden_paths: Vec<String>,
    /// Acceptance criteria for the prompt
    pub acceptance_criteria: Vec<String>,
    /// Command to verify the prompt's completion
    pub verify_command: Option<String>,
    /// Current status of the prompt
    pub status: PromptStatus,
    /// Number of retries attempted
    pub retry_count: u8,
}

/// Prompt status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PromptStatus {
    Pending,
    InProgress,
    Verifying,
    Passed,
    Failed,
}

impl Default for PromptStatus {
    fn default() -> Self {
        PromptStatus::Pending
    }
}

/// Represents the prompt queue for a specific project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptQueue {
    /// Identifier of the parent project
    pub project_id: String,
    /// High-level goal description
    pub goal: String,
    /// Collection of prompt cards in the queue
    pub prompts: Vec<PromptCard>,
}

/// Model configuration for AI provider settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    /// AI provider (Ollama, OpenAICompatible, Anthropic, OpenAI)
    pub provider: ModelProvider,
    /// Base URL for the API endpoint
    pub base_url: String,
    /// Name of the model to use
    pub model_name: String,
    /// Environment variable name containing the API key (never stored in git)
    pub api_key_env_var: String,
}

/// Model provider enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModelProvider {
    Ollama,
    OpenAICompatible,
    Anthropic,
    OpenAI,
}

impl Default for ModelProvider {
    fn default() -> Self {
        ModelProvider::Ollama
    }
}

impl Default for ModelConfig {
    fn default() -> Self {
        ModelConfig {
            provider: ModelProvider::Ollama,
            base_url: String::new(),
            model_name: String::new(),
            api_key_env_var: String::new(),
        }
    }
}

/// Represents the full application registry containing all project entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Registry {
    /// All project entries
    pub projects: Vec<ProjectEntry>,
}

impl Default for Registry {
    fn default() -> Self {
        Registry { projects: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_entry_serialization_round_trip() {
        let entry = ProjectEntry {
            id: "proj-001".to_string(),
            name: "Test Project".to_string(),
            path: "/path/to/project".to_string(),
            status: ProjectStatus::Active,
            stack: "stack-alpha".to_string(),
            last_commit: Some("abc123".to_string()),
            gaps: vec!["gap-1".to_string(), "gap-2".to_string()],
        };

        let json = serde_json::to_string(&entry).unwrap();
        let deserialized: ProjectEntry = serde_json::from_str(&json).unwrap();

        assert_eq!(entry.id, deserialized.id);
        assert_eq!(entry.name, deserialized.name);
        assert_eq!(entry.path, deserialized.path);
        assert_eq!(entry.status, deserialized.status);
        assert_eq!(entry.stack, deserialized.stack);
        assert_eq!(entry.last_commit, deserialized.last_commit);
        assert_eq!(entry.gaps, deserialized.gaps);
    }

    #[test]
    fn test_prompt_card_serialization_round_trip() {
        let card = PromptCard {
            id: "P01".to_string(),
            title: "Test Prompt".to_string(),
            objective: "Test objective".to_string(),
            allowed_paths: vec!["/allowed".to_string()],
            forbidden_paths: vec!["/forbidden".to_string()],
            acceptance_criteria: vec!["criteria-1".to_string()],
            verify_command: Some("cargo test".to_string()),
            status: PromptStatus::Pending,
            retry_count: 0,
        };

        let json = serde_json::to_string(&card).unwrap();
        let deserialized: PromptCard = serde_json::from_str(&json).unwrap();

        assert_eq!(card.id, deserialized.id);
        assert_eq!(card.title, deserialized.title);
        assert_eq!(card.objective, deserialized.objective);
        assert_eq!(card.allowed_paths, deserialized.allowed_paths);
        assert_eq!(card.forbidden_paths, deserialized.forbidden_paths);
        assert_eq!(card.acceptance_criteria, deserialized.acceptance_criteria);
        assert_eq!(card.verify_command, deserialized.verify_command);
        assert_eq!(card.status, deserialized.status);
        assert_eq!(card.retry_count, deserialized.retry_count);
    }

    #[test]
    fn test_prompt_queue_serialization_round_trip() {
        let queue = PromptQueue {
            project_id: "proj-001".to_string(),
            goal: "Test goal".to_string(),
            prompts: vec![PromptCard {
                id: "P01".to_string(),
                title: "Test Prompt".to_string(),
                objective: "Test objective".to_string(),
                allowed_paths: vec![],
                forbidden_paths: vec![],
                acceptance_criteria: vec![],
                verify_command: None,
                status: PromptStatus::Pending,
                retry_count: 0,
            }],
        };

        let json = serde_json::to_string(&queue).unwrap();
        let deserialized: PromptQueue = serde_json::from_str(&json).unwrap();

        assert_eq!(queue.project_id, deserialized.project_id);
        assert_eq!(queue.goal, deserialized.goal);
        assert_eq!(queue.prompts.len(), deserialized.prompts.len());
    }

    #[test]
    fn test_model_config_defaults() {
        let config = ModelConfig::default();
        assert_eq!(config.provider, ModelProvider::Ollama);
        assert!(config.base_url.is_empty());
        assert!(config.model_name.is_empty());
        assert!(config.api_key_env_var.is_empty());
    }

    #[test]
    fn test_model_provider_serialization() {
        let json = serde_json::to_string(&ModelProvider::Ollama).unwrap();
        assert_eq!(json, "\"Ollama\");

        let deserialized: ModelProvider = serde_json::from_str("\"OpenAI\"").unwrap();
        assert_eq!(deserialized, ModelProvider::OpenAI);
    }

    #[test]
    fn test_project_status_serialization() {
        let json = serde_json::to_string(&ProjectStatus::Active).unwrap();
        assert_eq!(json, "\"Active\"");

        let deserialized: ProjectStatus = serde_json::from_str("\"Completed\"").unwrap();
        assert_eq!(deserialized, ProjectStatus::Completed);
    }

    #[test]
    fn test_prompt_status_serialization() {
        let json = serde_json::to_string(&PromptStatus::Pending).unwrap();
        assert_eq!(json, "\"Pending\"");

        let deserialized: PromptStatus = serde_json::from_str("\"Failed\"").unwrap();
        assert_eq!(deserialized, PromptStatus::Failed);
    }
}