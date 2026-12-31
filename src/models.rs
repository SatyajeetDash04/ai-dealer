use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct LocalModel {
    pub name: String,
    pub path: Option<PathBuf>,
    pub size_gb: f32,
    pub source: String, // "ollama" | "local"
}

pub fn scan_models(ollama_url: &str, models_dir: &Path) -> Vec<LocalModel> {
    let mut models = Vec::new();
    let tags_url = format!("{}/api/tags", ollama_url.trim_end_matches('/'));

    // 1. Fetch friendly model names from Ollama API
    if let Ok(client) = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_millis(800))
        .build()
    {
        if let Ok(res) = client.get(&tags_url).send() {
            if let Ok(val) = res.json::<serde_json::Value>() {
                if let Some(arr) = val["models"].as_array() {
                    for m in arr {
                        let name = m["name"].as_str().unwrap_or("").trim().to_string();
                        if name.is_empty() {
                            continue;
                        }
                        let size_bytes = m["size"].as_u64().unwrap_or(0);
                        let size_gb = size_bytes as f32 / (1024.0 * 1024.0 * 1024.0);
                        models.push(LocalModel {
                            name,
                            path: None,
                            size_gb,
                            source: "ollama".into(),
                        });
                    }
                }
            }
        }
    }

    // 2. Scan the configured models directory for standalone *.gguf files
    if let Ok(entries) = fs::read_dir(models_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .and_then(|s| s.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("gguf"))
                .unwrap_or(false)
            {
                let name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown.gguf")
                    .to_string();
                let size_gb = entry
                    .metadata()
                    .map(|m| m.len() as f32 / (1024.0 * 1024.0 * 1024.0))
                    .unwrap_or(0.0);
                models.push(LocalModel {
                    name,
                    path: Some(path),
                    size_gb,
                    source: "local".into(),
                });
            }
        }
    }

    models.sort_by(|a, b| a.source.cmp(&b.source).then(a.name.cmp(&b.name)));
    models
}
