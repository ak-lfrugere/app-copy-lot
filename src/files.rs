//! The list of files to retrieve: cleaning, directory checks and analysis.
//! Source files are only read; the analysis writes nothing.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::media::{self, Media};

pub const EXTENSION: &str = "pptx";

#[derive(Debug, PartialEq)]
pub enum Status {
    /// Analysis: the file would be copied; nothing was done.
    Copyable,
    AlreadyPresent,
    NotFound,
    InvalidName,
    Error(String),
}

impl Status {
    pub fn label(&self) -> String {
        match self {
            Status::Copyable => "-".to_string(),
            Status::AlreadyPresent => "Already present, skipped".to_string(),
            Status::NotFound => "Not found".to_string(),
            Status::InvalidName => "Invalid name".to_string(),
            Status::Error(reason) => format!("Error: {reason}"),
        }
    }
}

pub struct Line {
    /// The name as typed, without extension.
    pub name: String,
    pub status: Status,
    /// Media of the source file; `None` when the file was not found.
    pub media: Option<Result<Media, String>>,
}

/// One name per line: spaces trimmed, empty lines ignored, no duplicates, sorted.
pub fn prepare(text: &str) -> Vec<String> {
    let mut names: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(String::from)
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Rejects any name that could point outside the source directory.
pub fn is_valid_name(name: &str) -> bool {
    name != "."
        && name != ".."
        && !name
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
}

/// Checks that the source directory exists and can be read.
pub fn check_source(dir: &Path) -> Result<(), String> {
    check_exists(dir, "source")?;
    match fs::read_dir(dir) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::PermissionDenied => Err(format!(
            "You are not allowed to read the source directory: {}",
            dir.display()
        )),
        Err(e) => Err(cannot_access(dir, e.kind())),
    }
}

/// Checks that the output directory exists.
pub fn check_output(dir: &Path) -> Result<(), String> {
    check_exists(dir, "output")
}

fn check_exists(dir: &Path, role: &str) -> Result<(), String> {
    match fs::metadata(dir) {
        Ok(meta) if meta.is_dir() => Ok(()),
        Ok(_) => Err(does_not_exist(dir, role)),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(does_not_exist(dir, role)),
        Err(e) => Err(cannot_access(dir, e.kind())),
    }
}

fn does_not_exist(dir: &Path, role: &str) -> String {
    format!("The {role} directory does not exist: {}", dir.display())
}

// Error kinds rather than OS messages, which Windows writes in its own language.
fn cannot_access(dir: &Path, kind: ErrorKind) -> String {
    format!("Cannot access {}: {kind}", dir.display())
}

pub fn analyze(names: &[String], source: &Path, output: &Path) -> Vec<Line> {
    names
        .iter()
        .map(|name| {
            let status = check(name, source, output);
            let media = match status {
                Status::Copyable | Status::AlreadyPresent => {
                    Some(media::inspect(&source.join(format!("{name}.{EXTENSION}"))))
                }
                _ => None,
            };
            Line {
                name: name.clone(),
                status,
                media,
            }
        })
        .collect()
}

/// Looks for `<name>.pptx` in the source and in the output, without writing anything.
pub fn check(name: &str, source: &Path, output: &Path) -> Status {
    if !is_valid_name(name) {
        return Status::InvalidName;
    }
    let file = format!("{name}.{EXTENSION}");
    match fs::metadata(source.join(&file)) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return Status::NotFound,
        Err(e) if e.kind() == ErrorKind::NotFound => return Status::NotFound,
        Err(e) => return Status::Error(e.kind().to_string()),
    }
    match output.join(&file).try_exists() {
        Ok(true) => Status::AlreadyPresent,
        Ok(false) => Status::Copyable,
        Err(e) => Status::Error(e.kind().to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("copy-lot-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn prepares_the_list() {
        let text = " DOC-2 \r\nDOC-1\n\n   \nDOC-2\nDOC-1\n";
        assert_eq!(prepare(text), ["DOC-1", "DOC-2"]);
        assert!(prepare(" \n\n\t\n").is_empty());
    }

    #[test]
    fn rejects_dangerous_names() {
        assert!(is_valid_name("DOC-0042"));
        assert!(is_valid_name("Super Puma 1.2"));
        for name in ["..", ".", "..\\secret", "a/b", "C:x", "a*", "a?", "a\u{7}"] {
            assert!(!is_valid_name(name), "{name}");
        }
    }

    #[test]
    fn checks_directories() {
        let dir = temp_dir("dirs");
        assert!(check_source(&dir).is_ok());
        assert!(check_output(&dir).is_ok());
        let missing = dir.join("missing");
        assert_eq!(
            check_source(&missing),
            Err(format!("The source directory does not exist: {}", missing.display()))
        );
        assert_eq!(
            check_output(&missing),
            Err(format!("The output directory does not exist: {}", missing.display()))
        );
        let file = dir.join("file.txt");
        fs::write(&file, b"x").unwrap();
        assert!(check_output(&file).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn analyzes_without_writing() {
        let source = temp_dir("analyze-src");
        let output = temp_dir("analyze-dst");
        fs::write(source.join("A.pptx"), b"source A").unwrap();
        fs::write(source.join("B.pptx"), b"source B").unwrap();
        fs::write(output.join("B.pptx"), b"already here").unwrap();
        let names = prepare("A\nB\nC\n..\n");
        let lines = analyze(&names, &source, &output);

        let statuses: Vec<&Status> = lines.iter().map(|l| &l.status).collect();
        assert_eq!(
            statuses,
            [&Status::InvalidName, &Status::Copyable, &Status::AlreadyPresent, &Status::NotFound]
        );
        assert_eq!(Status::Copyable.label(), "-");
        // Media are read for files found in the source only; these are not archives.
        let media: Vec<bool> = lines.iter().map(|l| matches!(l.media, Some(Err(_)))).collect();
        assert_eq!(media, [false, true, true, false]);
        assert!(lines[0].media.is_none() && lines[3].media.is_none());
        // Nothing was copied or changed.
        assert!(!output.join("A.pptx").exists());
        assert_eq!(fs::read(output.join("B.pptx")).unwrap(), b"already here");
        assert_eq!(fs::read(source.join("A.pptx")).unwrap(), b"source A");
        fs::remove_dir_all(&source).unwrap();
        fs::remove_dir_all(&output).unwrap();
    }
}
