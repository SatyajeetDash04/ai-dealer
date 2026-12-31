use crate::sessions::data_root;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum TrickSource {
    Predefined,
    UserDefined,
}

impl TrickSource {
    pub fn label(&self) -> &'static str {
        match self {
            TrickSource::Predefined => "house",
            TrickSource::UserDefined => "custom",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Trick {
    pub name: String,
    pub source: TrickSource,
    pub path: PathBuf,
    pub description: String,
    pub body: String,
}

pub fn tricks_root() -> PathBuf {
    data_root().join("tricks")
}

pub fn predefined_dir() -> PathBuf {
    tricks_root().join("predefined")
}

pub fn user_defined_dir() -> PathBuf {
    tricks_root().join("user-defined")
}

pub fn ensure_tricks() {
    let pre = predefined_dir();
    let usr = user_defined_dir();
    let _ = fs::create_dir_all(&pre);
    let _ = fs::create_dir_all(&usr);

    // Seed predefined House Tricks only if they don't exist yet
    let defaults = [
        (
            "code-review.md",
            "Structured code review focusing on bugs, clarity, and edge cases.\n\n\
             Follow this flow:\n\
             1. **Summary**: 1-2 sentences on what the code does.\n\
             2. **Critical Issues**: Bugs, security flaws, or crashes (with exact fixes).\n\
             3. **Edge Cases**: Unhandled inputs or error paths.\n\
             4. **Improvements**: Readability, performance, or idiomatic refactors.\n",
        ),
        (
            "debug-flow.md",
            "Step-by-step root cause debugging workflow.\n\n\
             Follow this flow:\n\
             1. **Symptom**: Restate the exact failure.\n\
             2. **Likely Root Causes**: Rank the top 2-3 causes.\n\
             3. **Verification**: Give minimal commands or checks to isolate the cause.\n\
             4. **Fix**: Provide the smallest targeted code change.\n",
        ),
        (
            "architect.md",
            "System design and implementation planning structure.\n\n\
             Follow this flow:\n\
             1. **Goal & Constraints**: Define requirements and tradeoffs.\n\
             2. **Module Breakdown**: List files/components and responsibilities.\n\
             3. **Data Flow**: Explain how state moves through the system.\n\
             4. **Implementation Order**: Give numbered build steps.\n",
        ),
    ];

    for (filename, content) in defaults {
        let path = pre.join(filename);
        if !path.exists() {
            let _ = fs::write(path, content);
        }
    }
}

pub fn load_tricks() -> Vec<Trick> {
    ensure_tricks();
    let mut tricks = Vec::new();
    load_from_dir(&predefined_dir(), TrickSource::Predefined, &mut tricks);
    load_from_dir(&user_defined_dir(), TrickSource::UserDefined, &mut tricks);

    tricks.sort_by(|a, b| a.name.cmp(&b.name));
    tricks
}

fn load_from_dir(dir: &Path, source: TrickSource, out: &mut Vec<Trick>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_md = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| e.eq_ignore_ascii_case("md"))
            .unwrap_or(false);
        if !is_md {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("trick")
            .to_string();
        let description = raw
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Custom workflow trick")
            .trim()
            .to_string();

        out.push(Trick {
            name,
            source: source.clone(),
            path,
            description,
            body: raw.trim().to_string(),
        });
    }
}
