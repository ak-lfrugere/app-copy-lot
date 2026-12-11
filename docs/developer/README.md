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

The user interface (`src/main_window.rs`) is only compiled for Windows: tests cover the
logic only.

## Code layout

| File | Role |
|---|---|
| `src/main.rs` | Entry point; no console window (`windows_subsystem = "windows"`) |
| `src/config.rs` | Reads and checks `copy-lot.ini` |
| `src/main_window.rs` | Main window |
| `app.manifest`, `app.rc`, `build.rs` | Manifest embedded in the executable: modern controls (ComCtl32 v6), no elevation |

- The interface uses [winsafe](https://crates.io/crates/winsafe), a thin wrapper over
  native Win32 controls: no runtime to ship and a small executable (about 300 KB),
  where a cross-platform GUI library weighed over 20 MB.
- Every message shown by the application is in English. OS error messages are
  replaced by the error kind, because Windows writes them in its own language.

## Mockups

The target design of the windows is in [docs/mockups](../mockups/README.md).
