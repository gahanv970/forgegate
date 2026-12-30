use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::api::path::data_dir;

/// Path to the registry.json file in the app data directory
pub fn registry_path() -> PathBuf {
    let mut p = data_dir().unwrap_or_else(|| PathBuf::from("."));
    p.push("forgegate");
    p.push("registry.json");
    p
}

/// Path to the config.json file in the app data directory
pub fn config_path() -> PathBuf {
    let mut p = data_dir().unwrap_or_else(|| PathBuf::from("."));
    p.push("forgegate");
    p.push("config.json");
    p
}

/// Load the registry from disk. Creates an empty default if the file is missing or invalid.
pub fn load_registry() -> Registry {
    let path = registry_path();
    if !path.exists() {
        return Registry::default();
    }
    match std::fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<Registry>(&content) {
            Ok(registry) => registry,
            Err(_) => Registry::default(),
        },
        Err(_) => Registry::default(),
    }
}

/// Save the registry to disk.
pub fn save_registry(registry: &Registry) -> Result<(), String> {
    let path = registry_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(registry).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(())
}

/// Load the model config from disk. Creates an empty default if the file is missing or invalid.
pub fn load_model_config() -> ModelConfig {
    let path = config_path();
    if !path.exists() {
        return ModelConfig::default();
    }
    match std::fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<ModelConfig>(&content) {
            Ok(config) => config,
            Err(_) => ModelConfig::default(),
        },
        Err(_) => ModelConfig::default(),
    }
}

/// Save the model config to disk.
pub fn save_model_config(config: &ModelConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn test_load_save_registry_default() {
        let registry = load_registry();
        assert!(registry.projects.is_empty());
    }

    #[test]
    fn test_load_nonexistent_registry() {
        // Create a temp path that doesn't exist
        let temp_dir = std::env::temp_dir().join("forgegate_test_");
        std::fs::create_dir_all(&temp_dir).ok();

        // We can't easily test the data_dir path without mocking,
        // so just verify the function runs without panic
        let _registry = load_registry();
    }

    #[test]
    fn test_save_and_load_registry_roundtrip() {
        let mut registry = Registry::default();
        registry.projects.push(ProjectEntry {
            id: "proj-001".to_string(),
            name: "Test Project".to_string(),
            path: "/path/to/project".to_string(),
            status: ProjectStatus::Active,
            stack: "stack-alpha".to_string(),
            last_commit: Some("abc123".to_string()),
            gaps: vec![],
        });

        // Save
        let save_result = save_registry(&registry);
        assert!(save_result.is_ok(), "save_registry should succeed: {:?}", save_result.err());

        // Load back
        let loaded = load_registry();
        assert_eq!(loaded.projects.len(), 1);
        assert_eq!(loaded.projects[0].id, "proj-001");
        assert_eq!(loaded.projects[0].name, "Test Project");
    }

    #[test]
    fn test_load_save_model_config_default() {
        let config = load_model_config();
        assert_eq!(config.provider, ModelProvider::Ollama);
    }

    #[test]
    fn test_save_and_load_model_config_roundtrip() {
        let mut config = ModelConfig::default();
        config.provider = ModelProvider::Anthropic;
        config.base_url = "https://api.anthropic.com".to_string();
        config.model_name = "claude-3-opus-20240229".to_string();
        config.api_key_env_var = "ANTHROPIC_API_KEY".to_string();

        // Save
        let save_result = save_model_config(&config);
        assert!(save_result.is_ok(), "save_model_config should succeed: {:?}", save_result.err());

        // Load back
        let loaded = load_model_config();
        assert_eq!(loaded.provider, ModelProvider::Anthropic);
        assert_eq!(loaded.base_url, "https://api.anthropic.com");
        assert_eq!(loaded.model_name, "claude-3-opus-20240229");
        assert_eq!(loaded.api_key_env_var, "ANTHROPIC_API_KEY");
    }

    #[test]
    fn test_config_path_creation() {
        // Test that config path function runs without error
        let _path = config_path();
    }
}