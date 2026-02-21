//! Replace Font Code - A CLI tool to replace font declarations in VS Code files.
//!
//! This tool searches for font declarations in `.js` and `.css` files
//! within the VS Code installation directory and replaces them with
//! a user-specified font.

use anyhow::Result;
use clap::{CommandFactory, Parser};

use crate::command::{AppSubcommand, Cli, print_completion};

mod command;
mod replacer;
mod vscode;

fn main() -> Result<()> {
    // Parse command-line arguments
    let cli = Cli::parse();

    // Show the completions
    if let Some(AppSubcommand::Completions { generator }) = cli.command {
        let mut cmd = Cli::command();

        print_completion(generator, &mut cmd);

        return Ok(());
    }

    // Validate required arguments
    let from = cli.from.as_ref().unwrap_or_else(|| {
        print!("Error: Missing required argument --from\n\n");

        Cli::command().print_help().unwrap();

        std::process::exit(1);
    });
    let to = cli.to.as_ref().unwrap_or_else(|| {
        print!("Error: Missing required argument --to\n\n");

        Cli::command().print_help().unwrap();

        std::process::exit(1);
    });

    // Locate VS Code installation path
    let vscode_path = vscode::get_vs_code_path().ok_or_else(|| {
        anyhow::anyhow!(
            "Could not find VS Code installation. \
             Please ensure VS Code is installed in the default location \
             (LOCALAPPDATA\\Programs\\Microsoft VS Code)."
        )
    })?;

    // Perform font replacement in all JS and CSS files
    replacer::replace_fonts(&vscode_path, &from, &to)?;

    Ok(())
}
