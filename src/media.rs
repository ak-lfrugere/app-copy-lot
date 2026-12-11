//! Media embedded in a .pptx (the `ppt/media/` folder of the ZIP archive).
//! The file is only read: only the list of names in the archive is walked.
//!
//! A `.pptx` is a ZIP archive; PowerPoint stores every embedded image, sound and
//! video in its `ppt/media/` folder, named `media<n>.<extension>` or
//! `image<n>.<extension>`. The extension tells the kind of media; images are not
//! counted. Reading the central directory of the archive is enough: nothing is
//! extracted or decompressed, so even a large presentation is inspected quickly.

use std::collections::BTreeMap;
use std::fs::File;
use std::path::Path;

/// Audio extensions, lower case.
const AUDIO: &[&str] = &[
    "mp3", "wav", "m4a", "wma", "aac", "aif", "aiff", "mid", "midi", "ogg", "flac",
];
/// Video extensions, lower case.
const VIDEO: &[&str] = &[
    "mp4", "m4v", "mov", "wmv", "avi", "mpg", "mpeg", "mkv", "webm", "asf", "3gp",
];

/// Audio counted by format (MP3, WAV…), videos grouped together.
#[derive(Debug, Default, PartialEq)]
pub struct Media {
    /// Number of audio files by format, upper case (`MP3`); sorted by format so that
    /// the label is stable.
    pub audio: BTreeMap<String, usize>,
    /// Number of video files, all formats together.
    pub videos: usize,
}

impl Media {
    /// Counts the media among the names of an archive's entries. Only entries under
    /// `ppt/media/` count; the extension is case-insensitive.
    pub fn from_names<'a>(names: impl Iterator<Item = &'a str>) -> Self {
        let mut media = Media::default();
        for name in names {
            let Some((_, extension)) = name
                .strip_prefix("ppt/media/")
                .and_then(|file| file.rsplit_once('.'))
            else {
                continue;
            };
            let extension = extension.to_ascii_lowercase();
            if AUDIO.contains(&extension.as_str()) {
                *media.audio.entry(extension.to_ascii_uppercase()).or_default() += 1;
            } else if VIDEO.contains(&extension.as_str()) {
                media.videos += 1;
            }
        }
        media
    }

    /// Adds the media of another file: used for the total under the results.
    pub fn add(&mut self, other: &Media) {
        for (format, count) in &other.audio {
            *self.audio.entry(format.clone()).or_default() += count;
        }
        self.videos += other.videos;
    }

    /// "2 MP3, 1 video"; empty when there is no media.
    pub fn label(&self) -> String {
        let mut parts: Vec<String> = self
            .audio
            .iter()
            .map(|(format, count)| format!("{count} {format}"))
            .collect();
        match self.videos {
            0 => {}
            1 => parts.push("1 video".to_string()),
            n => parts.push(format!("{n} videos")),
        }
        parts.join(", ")
    }
}

/// Lists the media of the presentation at `path`.
///
/// # Errors
///
/// The error kind when the file cannot be opened, or the reason given by the `zip`
/// crate when it is not a valid ZIP archive (a renamed file, a damaged copy…).
pub fn inspect(path: &Path) -> Result<Media, String> {
    // Error kind rather than the OS message, which Windows writes in its own language.
    let file = File::open(path).map_err(|e| e.kind().to_string())?;
    let archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let names = archive
        .file_names()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(Media::from_names(names.iter().map(|name| name.as_ref())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn counts_audio_by_format_and_groups_videos() {
        let names = [
            "ppt/media/media1.mp3",
            "ppt/media/media2.MP3",
            "ppt/media/media3.wav",
            "ppt/media/media4.mp4",
            "ppt/media/media5.wmv",
            "ppt/media/image1.png",
            "ppt/slides/slide1.xml",
            "docProps/sound.mp3",
        ];
        let media = Media::from_names(names.into_iter());
        assert_eq!(media.label(), "2 MP3, 1 WAV, 2 videos");
        assert_eq!(Media::default().label(), "");
    }

    #[test]
    fn adds_media() {
        let mut total = Media::from_names(["ppt/media/a.mp3", "ppt/media/b.mp4"].into_iter());
        total.add(&Media::from_names(["ppt/media/c.mp3"].into_iter()));
        assert_eq!(total.label(), "2 MP3, 1 video");
    }

    #[test]
    fn inspects_a_real_archive() {
        let path = std::env::temp_dir().join(format!("copy-lot-media-{}.pptx", std::process::id()));
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        let options =
            zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for name in ["ppt/slides/slide1.xml", "ppt/media/media1.mp3", "ppt/media/media2.mp4"] {
            zip.start_file(name, options).unwrap();
            zip.write_all(b"x").unwrap();
        }
        zip.finish().unwrap();

        let result = inspect(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(result.unwrap().label(), "1 MP3, 1 video");
    }

    #[test]
    fn reports_a_file_that_is_not_an_archive() {
        let path = std::env::temp_dir().join(format!("copy-lot-not-zip-{}.pptx", std::process::id()));
        std::fs::write(&path, b"not an archive").unwrap();
        let result = inspect(&path);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err());
    }
}
