pub mod cli;
pub mod config;
pub mod file_ops;
pub mod output;
pub mod syntax;

use anyhow::Result;

pub fn run() -> Result<()> {
    let args = cli::Args::parse_args();
    let config = config::Config::from_args(args)?;

    let files = file_ops::collect_files(&config)?;
    let content = output::format_files(&files, &config)?;
    output::write_output(&content, &config.output_target)?;

    Ok(())
}
