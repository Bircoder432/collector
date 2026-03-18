use crate::config::Config;
use anyhow::Result;
use std::path::PathBuf;
use walkdir::WalkDir;

pub struct FileEntry {
    pub path: PathBuf,
    pub content: String,
}

pub fn collect_files(config: &Config) -> Result<Vec<FileEntry>> {
    let mut files = Vec::new();
    let mut seen_paths = std::collections::HashSet::new();

    collect_from_base_dir(config, &mut files, &mut seen_paths)?;

    for include_path in &config.include_paths {
        if seen_paths.contains(include_path) {
            continue;
        }

        if include_path.is_file() {
            if let Some(entry) = process_single_file(include_path, config)? {
                files.push(entry);
                seen_paths.insert(include_path.clone());
            }
        } else if include_path.is_dir() {
            collect_from_directory(include_path, config, &mut files, &mut seen_paths, true)?;
        }
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(files)
}

fn collect_from_base_dir(
    config: &Config,
    files: &mut Vec<FileEntry>,
    seen_paths: &mut std::collections::HashSet<PathBuf>,
) -> Result<()> {
    if config.recursive {
        collect_from_directory(&config.base_dir, config, files, seen_paths, true)?;
    } else {
        let entries = std::fs::read_dir(&config.base_dir)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() && !seen_paths.contains(&path) {
                if let Some(file_entry) = process_single_file(&path, config)? {
                    files.push(file_entry);
                    seen_paths.insert(path);
                }
            }
        }
    }
    Ok(())
}

fn collect_from_directory(
    dir: &PathBuf,
    config: &Config,
    files: &mut Vec<FileEntry>,
    seen_paths: &mut std::collections::HashSet<PathBuf>,
    recursive: bool,
) -> Result<()> {
    let walker = WalkDir::new(dir).follow_links(false);

    for entry in walker {
        let entry = entry?;
        let path = entry.path().to_path_buf();

        if seen_paths.contains(&path) {
            continue;
        }

        if config.is_excluded(&path) {
            continue;
        }

        if entry.file_type().is_file() {
            if let Some(file_entry) = process_single_file(&path, config)? {
                files.push(file_entry);
                seen_paths.insert(path);
            }
        } else if entry.file_type().is_dir() && !recursive {
            continue;
        }
    }

    Ok(())
}

fn process_single_file(path: &PathBuf, config: &Config) -> Result<Option<FileEntry>> {
    if config.is_excluded(path) {
        return Ok(None);
    }

    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

    if !config.matches_pattern(file_name) {
        return Ok(None);
    }

    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Не удалось прочитать файл: {}", path.display()))?;

    Ok(Some(FileEntry {
        path: path.clone(),
        content,
    }))
}

use anyhow::Context;
