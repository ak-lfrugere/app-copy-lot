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

## Signing (planned, not implemented)

The executable is not signed yet. The plan, for when it is needed (SmartScreen or
AppLocker blocking an unknown publisher):

- **Certificate**: self-signed code signing certificate, `CN=th42.fr`, RSA 3072,
  SHA-256, three years. Its public part (`codesign.cer`) is deployed by GPO to the
  **Trusted Root Certification Authorities** and **Trusted Publishers** stores of
  the workstations. A certificate and its key already exist outside the repository
  (`secrets/`, ignored by Git), valid until 10 December 2029.
- **Containers**: two more Podman Compose services on the builder image, which gets
  `osslsigncode` and `openssl`:
  - `certgen`, run once: creates the key and the certificate with `openssl`, writes
    the key and its password to `secrets/` and the public certificate to
    `certs/codesign.cer` (committed). It refuses to run while a key exists, so that
    a key is never lost.
  - `sign`, run after `build`: signs `dist/copy-lot.exe` in place with
    `osslsigncode`. It only sees `dist/` and `secrets/` (read only); the `build`
    container already cannot see `secrets/`.
- **Timestamp**: DigiCert (`http://timestamp.digicert.com`), so that the signature
  stays valid after the certificate expires. Signing then needs Internet access;
  only the hash of the executable is sent.
- **Check**: `Get-AuthenticodeSignature dist\copy-lot.exe` must say `Valid` on a
  workstation that has the certificate.
- **Key**: never committed; keep a copy in a safe place, or the next version cannot
  be signed with the same certificate.

## Tests

Tests run on Linux in the same container:

```powershell
podman compose run --rm build cargo test
```

The user interface (`src/main_window.rs`, `src/results_window.rs`) is only compiled
for Windows: tests cover the logic only. The tests in `src/files.rs` create their
files in the system temporary directory and delete them afterwards.

## Code documentation

Each module starts with a `//!` comment giving its role and its rules; functions,
types and fields carry `///` comments, with the error messages they return. Comments
inside functions only explain why, where the code alone does not say it.

To browse it, generate the documentation, Windows interface included:

```powershell
podman compose run --rm build cargo doc --no-deps --document-private-items --target x86_64-pc-windows-gnu
```

The pages are written to the `target` volume. To check that every link and code
block in the comments is valid, as before each commit:

```powershell
podman compose run --rm -e RUSTDOCFLAGS="-D warnings" build cargo doc --no-deps --document-private-items --target x86_64-pc-windows-gnu
```

## Code layout

| File | Role |
|---|---|
| `src/main.rs` | Entry point; no console window (`windows_subsystem = "windows"`) |
| `src/config.rs` | Reads and checks `copy-lot.ini` |
| `src/files.rs` | Cleans the list of files, checks the directories, analyzes or copies each file |
| `src/media.rs` | Lists the audio and video embedded in a `.pptx` (its `ppt/media/` folder) |
| `src/main_window.rs` | Main window |
| `src/results_window.rs` | Results window, one coloured row per file, with its media and the total |
| `app.manifest`, `app.rc`, `build.rs` | Resources embedded in the executable: manifest (modern controls, no elevation), icon, logo |
| `assets/` | Application icon (`copy-lot.ico`), Akkodis logo bitmaps (`logo-<scale>.bmp`) and their source (`akkodis-wordmark.png`) |
| `tools/make-assets.ps1` | Regenerates the icon and the logo bitmaps |

- The interface uses [winsafe](https://crates.io/crates/winsafe), a thin wrapper over
  native Win32 controls: no runtime to ship and a small executable (about 650 KB:
  a quarter of it the logo bitmaps, a fifth the `zip` crate),
  where a cross-platform GUI library weighed over 20 MB.
- The copy opens each output file in "create only" mode (`create_new`): an existing
  file is never overwritten, even one created between the check and the copy. A copy
  that fails halfway is deleted, so that it cannot pass for the right file later.
- Before copying, Retrieve sources creates and deletes an empty probe file
  (`.copy-lot-<process id>.tmp`) in the output directory: on Windows, trying to
  write is the only reliable way to know whether writing is allowed. Analyze skips
  this check, because it writes nothing.
- A `.pptx` is a ZIP archive. The [zip](https://crates.io/crates/zip) crate, without
  its default features, reads the list of names in the archive: nothing is extracted
  or decompressed, and the source file is opened read only.
- Every message shown by the application is in English. OS error messages are
  replaced by the error kind, because Windows writes them in its own language.
- Read the text of an edit control with `text_of()` in `src/main_window.rs`, not
  winsafe's `text()`: winsafe reports an empty text as an error when an earlier
  Windows call left an error code behind, and that error would close the window.

## Icon and logo

The icon (rotor slide) and the Akkodis Digital Factory logo follow the mockups. The
logo is a bitmap resource per display scale (100, 125, 150, 200 %); the window picks
the closest one. To change them, edit `tools/make-assets.ps1` or replace
`assets/akkodis-wordmark.png` (white and yellow wordmark on a transparent
background), then run on Windows:

```powershell
powershell -ExecutionPolicy Bypass -File tools/make-assets.ps1
```

The generated files are committed: the container build only embeds them.

## Mockups

The target design of the windows is in [docs/mockups](../mockups/README.md).
