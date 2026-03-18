use clap::Parser;
use std::path::PathBuf;

#[derive(Clone, Parser, Debug)]
#[command(name = "file-collector")]
#[command(about = "Utility for collecting and outputting file contents")]
pub struct Args {
    /// Directory to scan
    pub dir: Option<PathBuf>,

    /// Show file names in output
    #[arg(long, short)]
    pub names: bool,

    /// Filler for separators
    #[arg(long, short)]
    pub filler: Option<String>,

    /// Length of the filler
    #[arg(long, short = 'F')]
    pub filler_length: Option<usize>,

    /// Recursive scan of directories
    #[arg(long, short)]
    pub recursive: bool,

    /// Path to the output file (if not specified, output to stdout)
    #[arg(long, short)]
    pub output: Option<PathBuf>,

    /// Exclude directories/files (can be multiple)
    #[arg(long, short)]
    pub exclude: Vec<String>,

    /// Include additional directories/files (can be multiple)
    #[arg(long, short)]
    pub include: Vec<PathBuf>,

    /// Regex pattern for filtering file names
    #[arg(long, short)]
    pub pattern: Option<String>,

    /// Enable syntax highlighting
    #[arg(long, short = 'S')]
    pub syntax_highlight: bool,

    /// Color of the file name (red, green, yellow, blue, magenta, cyan, white)
    #[arg(long, default_value = "cyan")]
    pub name_color: String,

    /// Color of the filler (red, green, yellow, blue, magenta, cyan, white)
    #[arg(long, default_value = "blue")]
    pub filler_color: String,

    /// Disable colors (useful for redirecting to file)
    #[arg(long)]
    pub no_color: bool,
}

impl Args {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
