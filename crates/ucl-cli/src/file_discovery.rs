use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use ucl_rules::core::Lang;

const SKIP_DIRS: &[&str] = &[
    ".git", "node_modules", "target", "vendor", ".venv", "venv", "__pycache__", ".idea",
    ".vscode", "dist", "build", ".cache", ".next", "coverage", ".tox",
];

pub(crate) fn classify(path: &Path) -> Option<Lang> {
    let name = path.file_name()?.to_str()?;
    let lower = name.to_ascii_lowercase();

    if lower == "dockerfile" || lower.starts_with("dockerfile.") || lower.ends_with(".dockerfile") {
        Some(Lang::Docker)
    } else if name == ".env" || name.starts_with(".env") {
        Some(Lang::Env)
    } else {
        None
    }
}

pub(crate) fn discover(paths: &[PathBuf]) -> Result<Vec<(PathBuf, Lang)>, Vec<String>> {
    let mut errors = Vec::new();
    let mut found = Vec::new();

    for path in paths {
        match fs::metadata(path) {
            Err(err) => errors.push(format!("{}: {err}", path.display())),
            Ok(metadata) => {
                if metadata.is_file() {
                    match classify(path) {
                        Some(lang) => found.push((path.clone(), lang)),
                        None => errors.push(format!(
                            "{}: not a .env or Dockerfile file (name must be `.env`, `.env.*`, \
                            `Dockerfile`, `Dockerfile.*` or `*.dockerfile`)",
                            path.display()
                        )),
                    }
                } else if metadata.is_dir() {
                    for entry in WalkDir::new(path)
                        .into_iter()
                        .filter_entry(|entry| {
                            if entry.depth() == 0 || !entry.file_type().is_dir() {
                                return true;
                            }

                            let name = entry.file_name().to_string_lossy();
                            !SKIP_DIRS.contains(&name.as_ref()) && !name.starts_with('.')
                        })
                    {
                        match entry {
                            Ok(entry) => {
                                if entry.file_type().is_file() {
                                    if let Some(lang) = classify(entry.path()) {
                                        found.push((entry.path().to_path_buf(), lang));
                                    }
                                }
                            },
                            Err(err) => errors.push(format!("{}: {err}", path.display())),
                        }
                    }
                } else {
                    errors.push(format!("{}: not a regular file or directory", path.display()));
                }
            },
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    found.sort();
    found.dedup();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_names() {
        assert_eq!(classify(Path::new(".env")), Some(Lang::Env));
        assert_eq!(classify(Path::new(".env.local")), Some(Lang::Env));
        assert_eq!(classify(Path::new(".env.production")), Some(Lang::Env));
        assert_eq!(classify(Path::new("Dockerfile")), Some(Lang::Docker));
        assert_eq!(classify(Path::new("Dockerfile.dev")), Some(Lang::Docker));
        assert_eq!(classify(Path::new("api.dockerfile")), Some(Lang::Docker));
        assert_eq!(classify(Path::new("dockerfile")), Some(Lang::Docker)); // case-insensitive
        assert_eq!(classify(Path::new("env.txt")), None);
        assert_eq!(classify(Path::new("src/main.rs")), None);
        assert_eq!(classify(Path::new("env")), None); // plain `env` is not a dotenv file
    }
}