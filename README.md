# WordGlass

WordGlass is a small Windows desktop dictionary and selection translator.

Created by [Armin Narimani](https://arminnarimani.ir).

**First public release: v0.1.0.** See [release notes](docs/releases/v0.1.0.md) and [publishing instructions](PUBLISHING.md).

## Features

- The app opens its translation window when it starts. Select text in another app and use `Ctrl+Shift+Space` (changeable in Settings), or click the floating `A↔ا` mark.
- The selected text is read through Windows UI Automation when possible. Clipboard fallback temporarily copies the selection and restores the clipboard afterward.
- A new lookup replaces the current translation window. Use **Copy result** to copy the displayed translation.
- The notification area menu opens WordGlass or exits it completely.
- Settings include **Appearance** (Liquid Glass, Soft, or Classic; System, Light, or Dark; badge shape, accent/text/background colors, opacity, size, and Vazir/IRANSans font choice) and About (version 0.1.0, Armin Narimani, arminnarimani.ir).
- Startup launch and each translation direction can be switched on or off.

## Dictionary

English-to-Persian lookup uses the bundled English-Persian Dictionary v3.1 package (164,524 entries). Lookup is offline. The app checks the source's GitHub Releases weekly and provides a manual update action in Settings. Selected text is not sent over the network.

Persian-to-English is enabled and uses the small starter set currently bundled with WordGlass. Its coverage is limited; the English-to-Persian dataset does not include a licensed reverse dictionary. The included English-to-Persian source is MIT licensed and its license ships beside the app. The source project notes that 7,016 frequent definitions were AI-rewritten and have not been reviewed by a human Persian editor.

## Download and install

Ready-to-run files are in `dist/`:

- `WordGlass.exe` runs directly.
- `WordGlass-Setup.exe` installs per-user under `%LOCALAPPDATA%\Programs\WordGlass`, creates a Start Menu launcher, and starts the app.
- Keep `English-Persian-Dictionary-LICENSE.txt` with the standalone executable when redistributing it. The installer also places it beside the installed app.

For this initial release, the built files are in `dist/`. GitHub release assets and their SHA-256 checksums are prepared using the steps in `PUBLISHING.md`.

## Build from source

Install stable Rust with the MSVC toolchain and Visual Studio's **Desktop development with C++** workload, then run from PowerShell:

```powershell
cargo check
cargo build --release
cargo build --release --manifest-path installer\Cargo.toml
```

The app embeds the English-Persian TSV and builds a local SQLite dictionary on first launch. The setup executable embeds the app and dictionary license.

## Licensing

The bundled English-Persian Dictionary dataset is MIT licensed; its license is in `data/English-Persian-Dictionary-LICENSE.txt`. WordGlass itself does not yet declare a source-code license. Choose and add a root `LICENSE` file before inviting reuse or contributions; the dataset license does not license the application's code.
