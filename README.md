# LingoLumia

LingoLumia is a Windows desktop dictionary and selection translator by [Armin Narimani](https://arminnarimani.ir).

**Current release: v1.0.3.** See the [release notes](docs/releases/v1.0.3.md) and [build and publishing guide](PUBLISHING.md).

## Features

- Select text in another Windows app and translate it with the configurable global hotkey (default `Ctrl+Shift+Space`) or the floating LingoLumia icon.
- Read selected text through Windows UI Automation when available; the clipboard fallback restores the previous clipboard contents.
- Show a small translation action icon beside selected text in apps that expose selection bounds through Windows UI Automation.
- Open one translation window at a time, copy the result, and exit fully from the notification-area menu.
- Configure translation directions, Windows startup, hotkey, colors, opacity, section-specific translation font sizes, pronunciation and example visibility, theme, floating-icon shape, and window style in Settings.
- Use the installer or the standalone executable. The installer provides a step-by-step wizard, installs per-user, creates a Start Menu shortcut, and can enable launch at sign-in.

## Dictionary and privacy

English-to-Persian lookup works offline with the bundled English-Persian Dictionary v3.1 dataset (164,524 entries). Selected text is not sent to the dictionary publisher. The app can check that publisher's GitHub Releases for dictionary updates.

Persian-to-English currently uses a small starter set, so coverage is limited. The English-Persian source notes that 7,016 frequent definitions were AI-rewritten and have not been reviewed by a human Persian editor.

## Download

The versioned `dist/v1.0.3/` folder contains release files after building:

- `LingoLumia.exe` is the portable application. Keep `English-Persian-Dictionary-LICENSE.txt` beside it when redistributing.
- `LingoLumia-Setup.exe` is the per-user installer. It installs the app and both license notices, creates a Start Menu launcher, and can enable startup launch.
- `LingoLumia-GPL-2.0.txt` contains the application's source license.
- `SHA256SUMS.txt` contains hashes for release assets.

## Build from source

On Windows, install stable Rust with the MSVC toolchain and Visual Studio's **Desktop development with C++** workload. From PowerShell at the repository root:

```powershell
cargo build --release
cargo build --release --manifest-path installer\Cargo.toml
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\release\lingolumia.exe dist\LingoLumia.exe -Force
Copy-Item installer\target\release\LingoLumia-Setup.exe dist\LingoLumia-Setup.exe -Force
Copy-Item data\English-Persian-Dictionary-LICENSE.txt dist\English-Persian-Dictionary-LICENSE.txt -Force
```

The application embeds the dictionary dataset and SQLite, so it does not need a separate runtime package. The Windows resource compiler from the Visual Studio C++ workload is used to embed the app icon and version information.

## License

LingoLumia source code is licensed under GNU General Public License v2 only; see [LICENSE](LICENSE). The bundled English-Persian Dictionary dataset has its own MIT license at `data/English-Persian-Dictionary-LICENSE.txt`.
