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

**Analyze** and **Retrieve sources** are not available yet: they stay greyed out
until the analysis and the copy are delivered.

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
