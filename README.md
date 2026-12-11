# Copy-Lot

Copy-Lot, your batch copy co-pilot: an Akkodis Windows application that retrieves
flight manual excerpts, stored as PowerPoint presentations (`.pptx`), from a source
directory selected by aircraft model (H160, H140…) into an output directory.

The user pastes a list of file names (an Excel column). Copy-Lot checks that each
file exists, copies it without ever modifying the sources or overwriting an
existing file, then shows the result for each file and the media (audio, video)
it contains.

## Build

Nothing to install on the workstation besides Podman: the Rust toolchain runs in a
Linux container that cross-compiles to Windows (`x86_64-pc-windows-gnu` target,
with mingw-w64).

```powershell
podman compose build build
podman compose run --rm build
```

Output: `dist\copy-lot.exe`.

- The crate registry cache and `target/` are kept in Podman volumes, so later builds
  are faster.
- The `build` container cannot see `secrets/`: dependency build scripts run
  arbitrary code during compilation.
- The release profile is tuned for size (`opt-level = "z"`, LTO, stripped symbols).

## License

Proprietary software. Copyright © 2026 Akkodis. All rights reserved.

Copying, distributing, modifying or disclosing this software to third parties, in
whole or in part, is prohibited without the prior written consent of Akkodis. See
[LICENSE](LICENSE).
