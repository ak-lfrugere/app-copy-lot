//! The list of files to retrieve: cleaning, directory checks, analysis and copy.
//!
//! Safety rules, which every function here keeps:
//!
//! - source files are only opened for reading;
//! - the analysis ([`Mode::Analyze`]) writes nothing;
//! - the copy ([`Mode::Retrieve`]) never overwrites a file in the output directory;
//! - a name that could point outside the source directory is refused
//!   ([`is_valid_name`]).
//!
//! The order of a run, driven by the main window: [`prepare`] the list, check the
//! directories ([`check_source`], [`check_output`], and [`check_writable`] for a
//! copy), then [`process`] each name.
//!
//! Messages are in English and use error kinds rather than OS messages, which
//! Windows writes in its own language.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::media::{self, Media};

/// Extension added to each name of the list: the user types names without it.
pub const EXTENSION: &str = "pptx";

/// What a run does with each file: the two buttons of the main window.
#[derive(Clone, Copy)]
pub enum Mode {
    /// Same checks as the copy, without writing anything.
    Analyze,
    /// Copies the files found.
    Retrieve,
}

/// Outcome for one file, shown in the Status column of the results.
#[derive(Debug, PartialEq)]
pub enum Status {
    /// Copy: the file was copied to the output directory.
    Copied,
    /// Analysis: the file would be copied; nothing was done.
    Copyable,
    /// A file with this name is already in the output directory; it is left as is.
    AlreadyPresent,
    /// No such file in the source directory.
    NotFound,
    /// The name contains a character not allowed in a file name (see [`is_valid_name`]).
    InvalidName,
    /// Any other failure, with the error kind (`permission denied`…).
    Error(String),
}

impl Status {
    /// Text of the Status column.
    pub fn label(&self) -> String {
        match self {
            Status::Copied => "Copied".to_string(),
            Status::Copyable => "-".to_string(),
            Status::AlreadyPresent => "Already present, skipped".to_string(),
            Status::NotFound => "Not found".to_string(),
            Status::InvalidName => "Invalid name".to_string(),
            Status::Error(reason) => format!("Error: {reason}"),
        }
    }
}

/// One row of the results: a name of the list and what happened to it.
pub struct Line {
    /// The name as typed, without extension.
    pub name: String,
    /// Outcome of the analysis or the copy.
    pub status: Status,
    /// Media of the source file; `None` when the file was not found or its name is
    /// invalid; `Some(Err(reason))` when the file is not a readable presentation.
    pub media: Option<Result<Media, String>>,
}

/// One name per line: spaces trimmed, empty lines ignored, no duplicates, sorted.
///
/// The text is usually an Excel column pasted into the list: lines end with `\r\n`
/// and cells may carry stray spaces. An empty result means there is nothing to do.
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
///
/// Path separators, `.` and `..` would let a name such as `..\secret` reach another
/// folder; the other characters refused are those Windows does not allow in a file
/// name, and control characters.
pub fn is_valid_name(name: &str) -> bool {
    name != "."
        && name != ".."
        && !name
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
}

/// Checks that the source directory exists and can be read.
///
/// # Errors
///
/// "The source directory does not exist", "You are not allowed to read the source
/// directory", or "Cannot access" with the error kind (a share that cannot be
/// reached, for instance).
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
///
/// # Errors
///
/// "The output directory does not exist" (also when the path is a file), or
/// "Cannot access" with the error kind.
pub fn check_output(dir: &Path) -> Result<(), String> {
    check_exists(dir, "output")
}

/// Checks that files can be created in the output directory, with a probe file
/// deleted at once: on Windows, trying is the only reliable test (access rights
/// combine ACLs, inheritance and share permissions).
///
/// Called before a copy only, so that a refused write stops the run with one clear
/// message instead of an error on every file. The probe name carries the process id,
/// so that two Copy-Lot running at once do not collide.
///
/// # Errors
///
/// "You are not allowed to write to the output directory", or "Cannot access" with
/// the error kind.
pub fn check_writable(dir: &Path) -> Result<(), String> {
    let probe = dir.join(format!(".copy-lot-{}.tmp", std::process::id()));
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&probe);
            Ok(())
        }
        // A leftover probe: the directory is writable enough to have held it.
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(e) if matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem) => {
            Err(format!(
                "You are not allowed to write to the output directory: {}",
                dir.display()
            ))
        }
        Err(e) => Err(cannot_access(dir, e.kind())),
    }
}

/// Checks that `dir` is an existing directory; `role` ("source", "output") names it
/// in the message.
fn check_exists(dir: &Path, role: &str) -> Result<(), String> {
    match fs::metadata(dir) {
        Ok(meta) if meta.is_dir() => Ok(()),
        Ok(_) => Err(does_not_exist(dir, role)),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(does_not_exist(dir, role)),
        Err(e) => Err(cannot_access(dir, e.kind())),
    }
}

/// Message for a missing directory.
fn does_not_exist(dir: &Path, role: &str) -> String {
    format!("The {role} directory does not exist: {}", dir.display())
}

/// Message for any other failure on a directory. Error kinds rather than OS
/// messages, which Windows writes in its own language.
fn cannot_access(dir: &Path, kind: ErrorKind) -> String {
    format!("Cannot access {}: {kind}", dir.display())
}

/// Analyzes or copies each name of the list, in order, and lists the media of each
/// file found in the source.
///
/// The directories must have been checked first. A failure on one file is recorded
/// in its [`Line`] and does not stop the others.
pub fn process(names: &[String], source: &Path, output: &Path, mode: Mode) -> Vec<Line> {
    names
        .iter()
        .map(|name| {
            let status = match mode {
                Mode::Analyze => check(name, source, output),
                Mode::Retrieve => copy(name, source, output),
            };
            // Media are read from the source, also for a file already in the output.
            let media = match status {
                Status::Copied | Status::Copyable | Status::AlreadyPresent => {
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
///
/// Returns the status the copy would give: [`Status::Copyable`] instead of
/// [`Status::Copied`].
pub fn check(name: &str, source: &Path, output: &Path) -> Status {
    if !is_valid_name(name) {
        return Status::InvalidName;
    }
    let file = format!("{name}.{EXTENSION}");
    match fs::metadata(source.join(&file)) {
        Ok(meta) if meta.is_file() => {}
        // A folder named like the file is not the presentation.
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

/// Copies `<name>.pptx` from `source` to `output`. The output file is opened in
/// "create only" mode: an existing file is never overwritten.
///
/// Opening in "create only" mode, rather than checking first and then writing,
/// leaves no gap in which another program could create the file. It also protects
/// the sources when the output directory is the source directory: the file exists,
/// so nothing is written.
pub fn copy(name: &str, source: &Path, output: &Path) -> Status {
    if !is_valid_name(name) {
        return Status::InvalidName;
    }
    let file = format!("{name}.{EXTENSION}");
    // `File::open` opens for reading only.
    let mut reader = match File::open(source.join(&file)) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Status::NotFound,
        Err(e) => return Status::Error(e.kind().to_string()),
    };
    let target = output.join(&file);
    let mut writer = match OpenOptions::new().write(true).create_new(true).open(&target) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Status::AlreadyPresent,
        Err(e) => return Status::Error(e.kind().to_string()),
    };
    // `sync_all` makes sure the data reached the disk (or the share) before the
    // file is reported as copied.
    match io::copy(&mut reader, &mut writer).and_then(|_| writer.sync_all()) {
        Ok(()) => Status::Copied,
        Err(e) => {
            // Do not leave a partial copy, which would later pass for the right file.
            drop(writer);
            let _ = fs::remove_file(&target);
            Status::Error(e.kind().to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A new empty directory in the system temporary directory; the process id keeps
    /// parallel test runs apart.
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
        let lines = process(&names, &source, &output, Mode::Analyze);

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

    #[test]
    fn copies_without_ever_overwriting() {
        let source = temp_dir("copy-src");
        let output = temp_dir("copy-dst");
        fs::write(source.join("A.pptx"), b"source A").unwrap();
        fs::write(source.join("B.pptx"), b"source B").unwrap();
        fs::write(output.join("B.pptx"), b"already here").unwrap();

        assert_eq!(copy("A", &source, &output), Status::Copied);
        assert_eq!(fs::read(output.join("A.pptx")).unwrap(), b"source A");
        assert_eq!(copy("A", &source, &output), Status::AlreadyPresent);
        assert_eq!(copy("B", &source, &output), Status::AlreadyPresent);
        assert_eq!(fs::read(output.join("B.pptx")).unwrap(), b"already here");
        assert_eq!(copy("C", &source, &output), Status::NotFound);
        assert_eq!(copy("..\\A", &source, &output), Status::InvalidName);
        // Sources unchanged.
        assert_eq!(fs::read(source.join("A.pptx")).unwrap(), b"source A");
        assert_eq!(fs::read(source.join("B.pptx")).unwrap(), b"source B");
        fs::remove_dir_all(&source).unwrap();
        fs::remove_dir_all(&output).unwrap();
    }

    #[test]
    fn never_touches_the_source_when_output_is_the_source() {
        let source = temp_dir("same");
        fs::write(source.join("A.pptx"), b"source A").unwrap();
        assert_eq!(copy("A", &source, &source), Status::AlreadyPresent);
        assert_eq!(fs::read(source.join("A.pptx")).unwrap(), b"source A");
        fs::remove_dir_all(&source).unwrap();
    }

    #[test]
    fn retrieves_and_inspects_the_files_found() {
        let source = temp_dir("retrieve-src");
        let output = temp_dir("retrieve-dst");
        fs::write(source.join("A.pptx"), b"not an archive").unwrap();
        let names = prepare("B\nA\nA\n");
        let lines = process(&names, &source, &output, Mode::Retrieve);

        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].name.as_str(), &lines[0].status), ("A", &Status::Copied));
        assert!(matches!(lines[0].media, Some(Err(_))));
        assert_eq!((lines[1].name.as_str(), &lines[1].status), ("B", &Status::NotFound));
        assert!(lines[1].media.is_none());
        fs::remove_dir_all(&source).unwrap();
        fs::remove_dir_all(&output).unwrap();
    }

    #[test]
    fn checks_the_output_is_writable_and_leaves_nothing() {
        let output = temp_dir("writable");
        assert!(check_writable(&output).is_ok());
        assert_eq!(fs::read_dir(&output).unwrap().count(), 0);
        fs::remove_dir_all(&output).unwrap();
    }
}
