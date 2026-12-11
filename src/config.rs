//! Reads `copy-lot.ini`: one source directory per aircraft model.
//!
//! The file sits next to `copy-lot.exe`, so that each workstation, or each copy of
//! the application on a shared drive, carries its own list of sources:
//!
//! ```ini
//! [sources]
//! H160 = \\server\share\manuals\H160
//! ```
//!
//! Every error is returned as a message ready to show the user, in English.

use std::io::ErrorKind;
use std::path::PathBuf;

/// Name of the configuration file, looked for in the folder of the executable.
pub const FILE_NAME: &str = "copy-lot.ini";

/// One `Model = directory` line of the `[sources]` section.
pub struct Source {
    /// Aircraft model, as shown in the Model list (`H160`, `Super Puma`…).
    pub model: String,
    /// Directory holding the `.pptx` files of this model; often a network share.
    pub directory: PathBuf,
}

/// Reads `copy-lot.ini`, located next to the executable.
///
/// # Errors
///
/// A message naming the file when it is missing (with a hint to start from
/// `copy-lot.ini.example`), not saved as UTF-8, unreadable, or rejected by [`parse`].
pub fn load() -> Result<Vec<Source>, String> {
    // Error kinds rather than OS messages, which Windows writes in its own language.
    let path = std::env::current_exe()
        .map_err(|e| format!("Cannot locate the executable: {}", e.kind()))?
        .with_file_name(FILE_NAME);
    let text = std::fs::read_to_string(&path).map_err(|e| match e.kind() {
        ErrorKind::NotFound => format!(
            "{} not found. Copy {FILE_NAME}.example next to the executable as {FILE_NAME}.",
            path.display()
        ),
        ErrorKind::InvalidData => format!("{} must be saved as UTF-8.", path.display()),
        kind => format!("Cannot read {}: {kind}", path.display()),
    })?;
    parse(&text).map_err(|e| format!("{}: {}", path.display(), e))
}

/// Parses the file content: `Model = directory` lines of the `[sources]` section,
/// `;` or `#` comments. The line order is kept: it is the order of the Model list.
///
/// Other sections are ignored, so that the file can grow without breaking older
/// versions. Section names are case-insensitive; a UTF-8 byte order mark, as written
/// by Notepad, is skipped.
///
/// # Errors
///
/// A message with the line number for a line without `=`, an empty model or
/// directory, or a model listed twice; and a message when no source is found.
pub fn parse(text: &str) -> Result<Vec<Source>, String> {
    let mut sources: Vec<Source> = Vec::new();
    // True between `[sources]` and the next section header.
    let mut in_sources = false;
    for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let number = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(section) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            in_sources = section.trim().eq_ignore_ascii_case("sources");
            continue;
        }
        if !in_sources {
            continue;
        }
        // Split on the first `=` only: a directory may contain one.
        let Some((model, directory)) = line.split_once('=') else {
            return Err(format!(
                "line {number}: \"{line}\" is not of the form Model = directory"
            ));
        };
        let (model, directory) = (model.trim(), directory.trim());
        if model.is_empty() || directory.is_empty() {
            return Err(format!("line {number}: empty model or directory"));
        }
        if sources.iter().any(|s| s.model == model) {
            return Err(format!("line {number}: model \"{model}\" is listed twice"));
        }
        sources.push(Source {
            model: model.to_string(),
            directory: PathBuf::from(directory),
        });
    }
    if sources.is_empty() {
        return Err("no source in the [sources] section".to_string());
    }
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn models(sources: &[Source]) -> Vec<&str> {
        sources.iter().map(|s| s.model.as_str()).collect()
    }

    #[test]
    fn reads_sources_in_order() {
        let text = "\u{feff}; comment\n[other]\nX = ignored\n[sources]\n\
                    H160 = \\\\nas\\doc\\Ansible\r\n# another comment\n\
                    Super Puma = C:\\Sources\\SP\n";
        let sources = parse(text).unwrap();
        assert_eq!(models(&sources), ["H160", "Super Puma"]);
        assert_eq!(sources[0].directory, PathBuf::from("\\\\nas\\doc\\Ansible"));
    }

    #[test]
    fn rejects_invalid_files() {
        assert!(parse("").is_err());
        assert!(parse("[sources]\nH160\n").is_err());
        assert!(parse("[sources]\nH160 =\n").is_err());
        assert!(parse("[sources]\nH160 = a\nH160 = b\n").is_err());
        assert!(parse("H160 = outside the section\n").is_err());
    }

    #[test]
    fn example_is_valid() {
        let sources = parse(include_str!("../copy-lot.ini.example")).unwrap();
        assert_eq!(models(&sources), ["H160", "H140", "H175", "Super Puma"]);
    }
}
