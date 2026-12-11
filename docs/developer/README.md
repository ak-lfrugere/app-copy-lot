# Copy-Lot: developer documentation

For what the application does and how to use it, see the [README](../../README.md).

## Build

Nothing to install on the workstation besides Podman: the Rust toolchain runs in a
Linux container that cross-compiles to Windows (`x86_64-pc-windows-gnu` target,
with mingw-w64).

```powershell
podman compose build build
podman compose run --rm build
```

Output: `dist\copy-lot.exe` and `dist\copy-lot.ini.example`, the sample
configuration described in the README.

- The crate registry cache and `target/` are kept in Podman volumes, so later builds
  are faster.
- The `build` container cannot see `secrets/`: dependency build scripts run
  arbitrary code during compilation.
- The release profile is tuned for size (`opt-level = "z"`, LTO, stripped symbols).

## Tests

Tests run on Linux in the same container:

```powershell
podman compose run --rm build cargo test
```
