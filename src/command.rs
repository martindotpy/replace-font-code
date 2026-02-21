//! Command-line interface definitions.
//!
//! This module defines the CLI structure and styling using clap's derive macros.

use clap::builder::styling::{AnsiColor, Effects};
use clap::builder::Styles;
use clap::{Command, Parser, Subcommand};
use clap_complete::{generate, Shell};

/// Clap v3-style help menu color configuration.
const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Green.on_default().effects(Effects::BOLD))
    .usage(AnsiColor::Green.on_default().effects(Effects::BOLD))
    .literal(AnsiColor::Cyan.on_default().effects(Effects::BOLD))
    .placeholder(AnsiColor::Cyan.on_default());

/// Command-line arguments for the font replacement tool.
#[derive(Parser, Debug)]
#[command(
    version,
    about,
    long_about = None,
    after_help = "Use `replace-font-code help` for more details.",
    styles = STYLES
)]
pub struct Cli {
    /// The font name to search for and replace.
    #[arg(short, long)]
    pub from: Option<String>,

    /// The new font name to use as replacement.
    #[arg(short, long)]
    pub to: Option<String>,

    /// Folder to search for files (defaults to VS Code installation directory).
    #[arg(short, long)]
    pub directory: Option<String>,

    #[command(subcommand)]
    pub command: Option<AppSubcommand>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum AppSubcommand {
    /// Generate shell completions.
    Completions {
        /// The shell to generate completions for.
        #[arg(value_enum)]
        generator: Shell,
    },
}

pub fn print_completion<G>(generator: G, cmd: &mut Command)
where
    G: clap_complete::Generator,
{
    generate(
        generator,
        cmd,
        cmd.get_name().to_string(),
        &mut std::io::stdout(),
    );
}
