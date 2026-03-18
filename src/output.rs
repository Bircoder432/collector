use crate::config::{Config, OutputTarget};
use crate::file_ops::FileEntry;
use crate::syntax::SyntaxHighlighter;
use anyhow::Result;
use owo_colors::OwoColorize;
use terminal_size::{Width, terminal_size};

pub fn format_files(files: &[FileEntry], config: &Config) -> Result<String> {
    let highlighter = SyntaxHighlighter::new();
    let mut result = String::new();
    let output_to_terminal = matches!(config.output_target, OutputTarget::Stdout);

    for (i, file) in files.iter().enumerate() {
        let formatted = format_single_file(file, config, output_to_terminal, &highlighter)?;

        if i > 0 && !result.is_empty() {
            result.push('\n');
        }
        result.push_str(&formatted);
    }

    Ok(result)
}

fn format_single_file(
    file: &FileEntry,
    config: &Config,
    output_to_terminal: bool,
    highlighter: &SyntaxHighlighter,
) -> Result<String> {
    let path_str = file.path.display().to_string();

    let highlighted_content = if config.syntax_highlight {
        highlighter.highlight_file(
            &file.content,
            &file.path,
            config.use_colors && output_to_terminal,
        )
    } else {
        file.content.clone()
    };

    let inner_content = if config.show_names {
        format!("{}\n{}", path_str, highlighted_content)
    } else {
        highlighted_content
    };

    match &config.filler {
        Some(filler) => {
            let total_width =
                calculate_width(&path_str, &inner_content, config, output_to_terminal)?;

            let colored_name = if config.use_colors && output_to_terminal {
                colorize_text(&path_str, config.name_color).to_string()
            } else {
                path_str.clone()
            };

            let header = build_centered_header(
                filler,
                total_width,
                &colored_name,
                config,
                output_to_terminal,
            );
            let line = build_colored_filler(filler, total_width, config, output_to_terminal);

            Ok(format!(
                "{header}\n{content}\n{line}",
                header = header,
                content = inner_content,
                line = line
            ))
        }
        None => Ok(inner_content),
    }
}

fn calculate_width(
    path_str: &str,
    content: &str,
    config: &Config,
    output_to_terminal: bool,
) -> Result<usize> {
    let base_width = if let Some(len) = config.filler_length {
        len
    } else {
        let max_content_len = content
            .lines()
            .map(|l| visible_length(l))
            .max()
            .unwrap_or(0);

        let path_len = visible_length(path_str);
        max_content_len.max(path_len)
    };

    let final_width = if output_to_terminal {
        if let Some((Width(term_width), _)) = terminal_size() {
            let term_width = term_width as usize;
            base_width.min(term_width)
        } else {
            base_width
        }
    } else {
        base_width
    };

    let min_width = visible_length(path_str) + 8;
    Ok(final_width.max(min_width))
}

fn visible_length(s: &str) -> usize {
    let mut len = 0;
    let mut in_escape = false;

    for c in s.chars() {
        if c == '\x1b' {
            in_escape = true;
        } else if in_escape {
            if c == 'm' {
                in_escape = false;
            }
        } else {
            len += 1;
        }
    }

    len
}

fn build_centered_header(
    filler: &str,
    total_width: usize,
    colored_name: &str,
    config: &Config,
    use_colors: bool,
) -> String {
    let name_visible_len = visible_length(colored_name);
    let remaining = total_width.saturating_sub(name_visible_len);

    let left_filler_len = remaining / 2;
    let right_filler_len = remaining - left_filler_len;

    let left_filler = build_colored_filler(filler, left_filler_len, config, use_colors);
    let right_filler = build_colored_filler(filler, right_filler_len, config, use_colors);

    format!("{}{}{}", left_filler, colored_name, right_filler)
}

fn build_colored_filler(filler: &str, length: usize, config: &Config, use_colors: bool) -> String {
    if filler.is_empty() || length == 0 {
        return String::new();
    }

    let mut result = String::new();
    while visible_length(&result) < length {
        result.push_str(filler);
    }

    let mut final_result = String::new();
    let mut current_len = 0;
    for c in result.chars() {
        if current_len >= length {
            break;
        }
        final_result.push(c);
        current_len += 1;
    }

    if use_colors && config.use_colors {
        colorize_text(&final_result, config.filler_color).to_string()
    } else {
        final_result
    }
}

fn colorize_text(text: &str, color: owo_colors::AnsiColors) -> String {
    match color {
        owo_colors::AnsiColors::Red => text.red().to_string(),
        owo_colors::AnsiColors::Green => text.green().to_string(),
        owo_colors::AnsiColors::Yellow => text.yellow().to_string(),
        owo_colors::AnsiColors::Blue => text.blue().to_string(),
        owo_colors::AnsiColors::Magenta => text.magenta().to_string(),
        owo_colors::AnsiColors::Cyan => text.cyan().to_string(),
        owo_colors::AnsiColors::White => text.white().to_string(),
        owo_colors::AnsiColors::Black => text.black().to_string(),
        _ => text.to_string(),
    }
}

pub fn write_output(content: &str, target: &OutputTarget) -> Result<()> {
    match target {
        OutputTarget::File(path) => {
            let clean_content = strip_ansi_codes(content);
            std::fs::write(path, clean_content)
                .with_context(|| format!("Не удалось записать в файл: {}", path.display()))?;
            println!("Вывод сохранён в: {}", path.display());
        }
        OutputTarget::Stdout => {
            println!("{}", content);
        }
    }
    Ok(())
}

fn strip_ansi_codes(s: &str) -> String {
    let mut result = String::new();
    let mut in_escape = false;

    for c in s.chars() {
        if c == '\x1b' {
            in_escape = true;
        } else if in_escape {
            if c.is_alphabetic() {
                in_escape = false;
            }
        } else {
            result.push(c);
        }
    }

    result
}

use anyhow::Context;
