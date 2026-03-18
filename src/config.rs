use crate::cli::Args;
use anyhow::{Context, Result};
use owo_colors::AnsiColors;
use regex::Regex;
use std::path::PathBuf;

pub struct Config {
    pub base_dir: PathBuf,
    pub show_names: bool,
    pub filler: Option<String>,
    pub filler_length: Option<usize>,
    pub recursive: bool,
    pub output_target: OutputTarget,
    pub exclude_patterns: Vec<String>,
    pub include_paths: Vec<PathBuf>,
    pub file_pattern: Option<Regex>,
    pub syntax_highlight: bool,
    pub name_color: AnsiColors,
    pub filler_color: AnsiColors,
    pub use_colors: bool,
}

pub enum OutputTarget {
    Stdout,
    File(PathBuf),
}

impl Config {
    pub fn from_args(args: Args) -> Result<Self> {
        let base_dir = args.dir.unwrap_or_else(|| PathBuf::from("."));

        if !base_dir.exists() {
            anyhow::bail!("Директория '{}' не существует", base_dir.display());
        }
        if !base_dir.is_dir() {
            anyhow::bail!("'{}' не является директорией", base_dir.display());
        }

        let file_pattern = match args.pattern {
            Some(p) => {
                Some(Regex::new(&p).with_context(|| format!("Некорректный regex паттерн: {}", p))?)
            }
            None => None,
        };

        for path in &args.include {
            if !path.exists() {
                anyhow::bail!("Include путь '{}' не существует", path.display());
            }
        }

        let output_target = match args.output {
            Some(path) => OutputTarget::File(path),
            None => OutputTarget::Stdout,
        };

        let use_colors = !args.no_color && matches!(output_target, OutputTarget::Stdout);

        Ok(Config {
            base_dir,
            show_names: args.names,
            filler: args.filler,
            filler_length: args.filler_length,
            recursive: args.recursive,
            output_target,
            exclude_patterns: args.exclude,
            include_paths: args.include,
            file_pattern,
            syntax_highlight: args.syntax_highlight,
            name_color: parse_color(&args.name_color),
            filler_color: parse_color(&args.filler_color),
            use_colors,
        })
    }

    pub fn is_excluded(&self, path: &std::path::Path) -> bool {
        let path_str = path.to_string_lossy();
        self.exclude_patterns.iter().any(|ex| path_str.contains(ex))
    }

    pub fn matches_pattern(&self, file_name: &str) -> bool {
        match &self.file_pattern {
            Some(re) => re.is_match(file_name),
            None => true,
        }
    }
}

fn parse_color(color: &str) -> AnsiColors {
    match color.to_lowercase().as_str() {
        "red" | "красный" => AnsiColors::Red,
        "green" | "зеленый" => AnsiColors::Green,
        "yellow" | "желтый" => AnsiColors::Yellow,
        "blue" | "синий" => AnsiColors::Blue,
        "magenta" | "пурпурный" => AnsiColors::Magenta,
        "cyan" | "циан" | "голубой" => AnsiColors::Cyan,
        "white" | "белый" => AnsiColors::White,
        "black" | "черный" => AnsiColors::Black,
        _ => AnsiColors::Cyan,
    }
}
