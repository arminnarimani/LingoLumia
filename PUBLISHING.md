# Build and publish LingoLumia v1.0.4

The GitHub repository is already connected as `arminnarimani/LingoLumia`. These commands build the portable app and guided installer, then publish the release assets. Publishing makes the release public; inspect the commit and files first.

## Build release files

Run from the project root in PowerShell. Rust MSVC and Visual Studio's C++ workload are required for the native Windows icon resources.

```powershell
cargo build --release
cargo build --release --manifest-path installer\Cargo.toml
$releaseDir = Join-Path (Get-Location) 'dist\v1.0.4'
New-Item -ItemType Directory -Force $releaseDir | Out-Null
Copy-Item target\release\lingolumia.exe (Join-Path $releaseDir 'LingoLumia.exe') -Force
Copy-Item installer\target\release\LingoLumia-Setup.exe (Join-Path $releaseDir 'LingoLumia-Setup.exe') -Force
Copy-Item LICENSE (Join-Path $releaseDir 'LingoLumia-GPL-2.0.txt') -Force
Copy-Item data\English-Persian-Dictionary-LICENSE.txt (Join-Path $releaseDir 'English-Persian-Dictionary-LICENSE.txt') -Force
$releaseHashes = @(Get-FileHash (Join-Path $releaseDir 'LingoLumia.exe'), (Join-Path $releaseDir 'LingoLumia-Setup.exe'), (Join-Path $releaseDir 'LingoLumia-GPL-2.0.txt'), (Join-Path $releaseDir 'English-Persian-Dictionary-LICENSE.txt') -Algorithm SHA256 |
  ForEach-Object { "$($_.Hash.ToLower())  $([System.IO.Path]::GetFileName($_.Path))" })
[System.IO.File]::WriteAllLines((Join-Path $releaseDir 'SHA256SUMS.txt'), $releaseHashes, [System.Text.UTF8Encoding]::new($false))
```

`LingoLumia.exe` is portable and can run from any folder. The installer is per-user, includes the app and its license notices, creates a Start Menu shortcut, and defaults to launching LingoLumia at Windows sign-in. No extra runtime package or administrator access is needed.

## Review and push source

The repository already exists and has an `origin` remote. Stage source files and review the exact list; build outputs and the old project ZIP are ignored.

```powershell
git add .gitignore README.md CHANGELOG.md PUBLISHING.md LICENSE Cargo.toml Cargo.lock build.rs src installer\Cargo.toml installer\Cargo.lock installer\build.rs installer\src docs data tools assets
git add "LingoLumia EN-Farsi Translation Icon.png"
git status --short
git diff --cached --check
git commit -m "Release LingoLumia v1.0.4"
git push origin main
```

## Publish the GitHub Release

Install and authenticate GitHub CLI if needed (`winget install --id GitHub.cli --exact`, then `gh auth login`). Publish the executable files, both license notices, and checksums:

```powershell
gh release create v1.0.4 `
  dist\v1.0.4\LingoLumia-Setup.exe `
  dist\v1.0.4\LingoLumia.exe `
  dist\v1.0.4\LingoLumia-GPL-2.0.txt `
  dist\v1.0.4\English-Persian-Dictionary-LICENSE.txt `
  dist\v1.0.4\SHA256SUMS.txt `
  --title "LingoLumia v1.0.4" `
  --notes-file docs\releases\v1.0.4.md
```

After publishing, check that the repository and release are public and verify the release asset downloads and SHA-256 values from a signed-out browser.
