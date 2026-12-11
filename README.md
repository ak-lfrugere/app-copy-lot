# Copy-Lot

Copy-Lot, your batch copy co-pilot: an Akkodis Windows application that retrieves
flight manual excerpts, stored as PowerPoint presentations (`.pptx`), from a source
directory selected by aircraft model (H160, H140…) into an output directory.

The user pastes a list of file names (an Excel column). Copy-Lot checks that each
file exists, copies it without ever modifying the sources or overwriting an
existing file, then shows the result for each file and the media (audio, video)
it contains.

## Usage

<img src="docs/images/main-window.png" alt="Copy-Lot main window" width="530">

1. Choose the aircraft model. The list comes from `copy-lot.ini` (see below).
2. Choose the output directory: type it, or click **Browse…**.
3. Paste the list of files to retrieve: one name per line, without `.pptx`.
   **Analyze** and **Retrieve sources** become available as soon as the list is not
   empty.
4. Click **Analyze** to check the list without copying anything, or **Retrieve
   sources** to copy the files. Spaces, empty lines and duplicates are ignored. A
   results window then shows each file with its status:

   | Status | Colour | Meaning |
   |---|---|---|
   | Copied | green | Copied to the output directory (Retrieve sources) |
   | `-` | green | Found in the source directory; would be copied (Analyze) |
   | Already present, skipped | orange | A file with this name is already in the output directory |
   | Not found | red | No such file in the source directory |
   | Invalid name | red | The name contains a character not allowed in a file name |

   For each file found in the source directory, the **Media** column lists the audio
   and video it contains: audio by format (`2 MP3, 1 WAV`), videos together
   (`1 video`). `—` means no media; `Cannot read` means the file is not a valid
   presentation. The total for the whole list is shown under the table. Images are
   not counted.

Copy-Lot never modifies the source files and never overwrites a file in the output
directory: a file already there is skipped, so running the same list again only
copies what is missing.

Copy-Lot stops with a message, before handling any file, when the list is empty
after cleaning ("Nothing to analyze.", "Nothing to retrieve."), when no model or
output directory is chosen, when the source or output directory does not exist,
when the source directory cannot be read, or, for Retrieve sources, when you are
not allowed to write to the output directory.

## Configuration: copy-lot.ini

Copy-Lot reads `copy-lot.ini` from the folder of `copy-lot.exe`. Start from
`copy-lot.ini.example`, delivered with the application: rename it to
`copy-lot.ini` and set the paths.

```ini
[sources]
H160 = \\server\share\manuals\H160
H140 = \\server\share\manuals\H140
```

- One line per aircraft model, `Model = directory`, in the `[sources]` section. The
  models appear in the list in the file order.
- Lines starting with `;` or `#` are comments.
- The file must be saved as UTF-8. Copy-Lot refuses a malformed line, an empty model
  or directory, a model listed twice, or a file without any source.
- If `copy-lot.ini` is missing or invalid, Copy-Lot shows the reason (file not
  found, line number of the error…) and stops.

## Building Copy-Lot

See the [developer documentation](docs/developer/README.md).

## License

Proprietary software. Copyright © 2026 Akkodis. All rights reserved.

Copying, distributing, modifying or disclosing this software to third parties, in
whole or in part, is prohibited without the prior written consent of Akkodis. See
[LICENSE](LICENSE).
