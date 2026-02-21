//! Font replacement logic for VS Code installation files.
//!
//! This module provides functionality to search and replace font declarations
//! in JavaScript and CSS files within a given directory.

use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use wax::Glob;

/// Formats a font name into a CSS font-family declaration pattern.
///
/// Fonts containing spaces are wrapped in quotes, while fonts without
/// spaces are used as-is. The resulting pattern includes a trailing
/// comma and quote character to match CSS font-family lists.
///
/// # Examples
///
/// ```
/// # use replace_font_code::replacer::format_font_pattern;
/// assert_eq!(format_font_pattern("Consolas", '"'), "Consolas, \"");
/// assert_eq!(format_font_pattern("JetBrains Mono", '"'), "\"JetBrains Mono\", \"");
/// ```
fn format_font_pattern(font: &str, quote_char: char) -> String {
    if font.contains(' ') {
        format!("{quote_char}{font}{quote_char}, {quote_char}")
    } else {
        format!("{font}, {quote_char}")
    }
}

/// Replaces font declarations in all `.js` and `.css` files within a directory.
///
/// This function searches for font-family declarations matching the `from` font
/// and replaces them with the `to` font. It processes files in parallel using
/// rayon for improved performance on large directories.
///
/// # Arguments
///
/// * `path` - The root directory to search for files
/// * `from` - The font name to replace
/// * `to` - The new font name to use
///
/// # Errors
///
/// Returns an error if:
/// - The glob pattern fails to compile
/// - A file cannot be read or written
pub fn replace_fonts(path: &Path, from: &str, to: &str) -> Result<()> {
    // Build font replacement patterns for both single and double quotes
    let double_quote_from = format_font_pattern(from, '"');
    let double_quote_to = format_font_pattern(to, '"');
    let single_quote_from = format_font_pattern(from, '\'');
    let single_quote_to = format_font_pattern(to, '\'');

    println!("Searching for font patterns: \"{from}\" -> \"{to}\"");

    // Build glob pattern matching both .js and .css files in a single pass
    let pattern = "**/*.{js,css}";
    let glob = Glob::new(pattern).context("Failed to compile glob pattern")?;

    // Process all matching files in parallel
    glob.walk(path)
        .par_bridge()
        .try_for_each(|entry| -> Result<()> {
            let entry = entry.context("Failed to read file path")?;
            let file_path = entry.path();

            // Skip directories, only process files
            if !file_path.is_file() {
                return Ok(());
            }

            // Read file contents
            let contents =
                std::fs::read_to_string(file_path).context("Failed to read file contents")?;

            // Skip files that don't contain the target font
            if !contents.contains(from) {
                return Ok(());
            }

            // Apply font pattern replacements (chained to avoid intermediate allocations from fold)
            let modified_contents = contents
                .replace(&double_quote_from, &double_quote_to)
                .replace(&single_quote_from, &single_quote_to);

            // Write modified contents back to file
            std::fs::write(file_path, modified_contents)
                .context("Failed to write modified file")?;

            // Log the modified file path
            println!("Modified: {}", file_path.display());

            Ok(())
        })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Creates test files with font declarations for testing.
    fn create_test_files(dir: &Path, font: &str) -> Result<()> {
        let quoted_single = if font.contains(' ') {
            format!("'{font}'")
        } else {
            font.to_string()
        };
        let quoted_double = if font.contains(' ') {
            format!("\"{font}\"")
        } else {
            font.to_string()
        };

        std::fs::create_dir_all(dir)?;

        // Create test JS file with font declarations
        std::fs::write(
            dir.join("test.js"),
            format!("{quoted_double}, \"Another font\"\n{quoted_single}, 'Yet another font'\n"),
        )?;

        // Create test CSS file with font declarations
        std::fs::write(
            dir.join("test.css"),
            format!("{quoted_double}, \"Another font\"\n{quoted_single}, 'Yet another font'\n"),
        )?;

        Ok(())
    }

    /// Removes test files and directory.
    fn cleanup_test_files(dir: &Path) -> Result<()> {
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    /// Test cases for font replacement covering all combinations
    /// of fonts with and without spaces.
    #[test]
    fn test_font_replacement() {
        let test_cases: &[(&str, &str)] = &[
            ("OldFont", "NewFont"),
            ("OldFont", "New Font"),
            ("Old Font", "NewFont"),
            ("Old Font", "New Font"),
        ];

        for (from, to) in test_cases {
            let test_dir = Path::new("test_data");

            // Setup: create test files
            create_test_files(test_dir, from).expect("Failed to create test files");

            // Execute: perform font replacement
            replace_fonts(test_dir, from, to).expect("Font replacement failed");

            // Verify: check that the new font is present in both files
            let js_contents =
                std::fs::read_to_string(test_dir.join("test.js")).expect("Failed to read JS file");
            let css_contents = std::fs::read_to_string(test_dir.join("test.css"))
                .expect("Failed to read CSS file");

            assert!(
                js_contents.contains(to),
                "JS file should contain '{to}' after replacing '{from}'"
            );
            assert!(
                css_contents.contains(to),
                "CSS file should contain '{to}' after replacing '{from}'"
            );

            // Cleanup: remove test files
            cleanup_test_files(test_dir).expect("Failed to cleanup test files");
        }
    }
}
