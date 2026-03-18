use owo_colors::{AnsiColors, OwoColorize};
use std::path::Path;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

pub struct SyntaxHighlighter {
    ps: SyntaxSet,
    ts: ThemeSet,
}

impl SyntaxHighlighter {
    pub fn new() -> Self {
        Self {
            ps: SyntaxSet::load_defaults_newlines(),
            ts: ThemeSet::load_defaults(),
        }
    }

    pub fn highlight_file(&self, content: &str, file_path: &Path, use_color: bool) -> String {
        if !use_color {
            return content.to_string();
        }

        let extension = file_path.extension().and_then(|e| e.to_str()).unwrap_or("");

        let syntax = self
            .ps
            .find_syntax_by_extension(extension)
            .or_else(|| self.ps.find_syntax_by_first_line(content))
            .unwrap_or_else(|| self.ps.find_syntax_plain_text());

        let theme = &self.ts.themes["base16-ocean.dark"];
        let mut highlighter = HighlightLines::new(syntax, theme);

        let mut highlighted = String::new();

        for line in LinesWithEndings::from(content) {
            let regions: Vec<(Style, &str)> = highlighter
                .highlight_line(line, &self.ps)
                .unwrap_or_default();

            for (style, text) in regions {
                let colored_text = if use_color {
                    apply_style(text, style)
                } else {
                    text.to_string()
                };
                highlighted.push_str(&colored_text);
            }
        }

        highlighted
    }
}

fn apply_style(text: &str, style: Style) -> String {
    let fg = style.foreground;
    let r = fg.r;
    let g = fg.g;
    let b = fg.b;

    let ansi_color = rgb_to_ansi(r, g, b);

    match ansi_color {
        AnsiColors::Red => text.red().to_string(),
        AnsiColors::Green => text.green().to_string(),
        AnsiColors::Yellow => text.yellow().to_string(),
        AnsiColors::Blue => text.blue().to_string(),
        AnsiColors::Magenta => text.magenta().to_string(),
        AnsiColors::Cyan => text.cyan().to_string(),
        AnsiColors::White => text.white().to_string(),
        AnsiColors::Black => text.black().to_string(),
        _ => text.white().to_string(),
    }
}

fn rgb_to_ansi(r: u8, g: u8, b: u8) -> AnsiColors {
    // Упрощённое преобразование RGB в ближайший ANSI цвет
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);

    if max < 50 {
        return AnsiColors::Black;
    }
    if max > 200 && (max - min) < 30 {
        return AnsiColors::White;
    }

    // Определяем доминирующий цвет
    let dominant = if r > g && r > b {
        AnsiColors::Red
    } else if g > r && g > b {
        AnsiColors::Green
    } else if b > r && b > g {
        AnsiColors::Blue
    } else if r > 150 && g > 150 {
        AnsiColors::Yellow
    } else if r > 150 && b > 150 {
        AnsiColors::Magenta
    } else if g > 150 && b > 150 {
        AnsiColors::Cyan
    } else {
        AnsiColors::White
    };

    dominant
}
