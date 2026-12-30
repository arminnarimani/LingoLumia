# Preparing and publishing a WordGlass release

This guide prepares the first public GitHub release, `v0.1.0`. Review the files and run these commands from the repository root in PowerShell. Publishing commands create a **public** GitHub repository and a public release; run them only after confirming the GitHub owner and that no private files are in the commit.

## 1. Install and authenticate GitHub CLI

Install GitHub CLI, then authenticate:

```powershell
winget install --id GitHub.cli --exact
gh auth login
gh auth status
```

## 2. Build the release files

```powershell
cargo build --release
cargo build --release --manifest-path installer\Cargo.toml
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\release\wordglass.exe dist\WordGlass.exe -Force
Copy-Item installer\target\release\WordGlass-Setup.exe dist\WordGlass-Setup.exe -Force
Copy-Item data\English-Persian-Dictionary-LICENSE.txt dist\English-Persian-Dictionary-LICENSE.txt -Force
$releaseHashes = @(Get-FileHash dist\WordGlass.exe, dist\WordGlass-Setup.exe, dist\English-Persian-Dictionary-LICENSE.txt -Algorithm SHA256 |
  ForEach-Object { "$($_.Hash.ToLower())  $([System.IO.Path]::GetFileName($_.Path))" })
[System.IO.File]::WriteAllLines((Join-Path (Get-Location) 'dist\SHA256SUMS.txt'), $releaseHashes, [System.Text.UTF8Encoding]::new($false))
```

Before publishing, install and open `dist\WordGlass-Setup.exe` on a clean Windows user account and confirm the app starts, the tray menu exits it, a selected word translates, and the installer leaves the dictionary license beside the app.

## 3. Initialize and review the Git repository

The project folder currently has no `.git` directory. Inspect the staged file list before committing so build output, local databases, credentials, and personal files are not included.

```powershell
git init
git branch -M main
git add .gitignore README.md CHANGELOG.md PUBLISHING.md Cargo.toml Cargo.lock src installer\Cargo.toml installer\Cargo.lock installer\src docs data tools
git status --short
git diff --cached --check
```

Add the root code license after choosing the terms you want to grant. The license in `data/English-Persian-Dictionary-LICENSE.txt` covers the bundled dictionary source, not WordGlass code. A public repository can be published without a root license, but that leaves the source under the default copyright terms and does not grant general reuse rights. Do not describe WordGlass as MIT-licensed unless you intentionally choose and add that license.

If you choose to add a root license, stage it too. Then commit the reviewed files (the `git add LICENSE` line is optional when no license has been chosen yet):

```powershell
git add LICENSE
git diff --cached --check
git commit -m "Prepare WordGlass v0.1.0 release"
```

If you choose a different license filename, adjust `git add LICENSE` accordingly.

## 4. Create the public repository and push

Replace `YOUR_GITHUB_OWNER` with the account or organization that should own the public project:

```powershell
gh repo create YOUR_GITHUB_OWNER/WordGlass --public --source . --remote origin --push
```

If the GitHub repository already exists, add its URL as `origin` and push instead:

```powershell
git remote add origin https://github.com/YOUR_GITHUB_OWNER/WordGlass.git
git push -u origin main
```

## 5. Publish the release and assets

```powershell
gh release create v0.1.0 `
  dist\WordGlass-Setup.exe `
  dist\WordGlass.exe `
  dist\English-Persian-Dictionary-LICENSE.txt `
  dist\SHA256SUMS.txt `
  --title "WordGlass v0.1.0" `
  --notes-file docs\releases\v0.1.0.md
```

After publication, verify the repository visibility, release page, asset downloads, and checksums from a signed-out browser.
