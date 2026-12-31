# LingoLumia dictionary data

## Product behavior

- On first launch the app creates a local SQLite database, imports the bundled English–Persian v3.1 TSV, checks the entry count and SQLite integrity, then activates the versioned database. The starter entries remain available as well.
- English-to-Persian word lookup is local and works offline. The selected text is never sent to the dictionary publisher.
- Settings can manually check for a newer TSV release. The app also checks at most once per week. The updater is pinned to the project's GitHub Releases API and accepts a TSV asset only from that repository's release-download path. It uses HTTPS, bounds the download size, checks the TSV schema and minimum row count, builds a temporary database, checks SQLite integrity, and switches the active version after import.
- The updater does not currently use signed manifests or a pinned signing key. It relies on HTTPS and the fixed GitHub repository path; a future publisher-owned signed manifest would provide stronger release authentication.
- Persian-to-English coverage remains the small starter set; the bundled large source is English-to-Persian only.

## Candidate sources

| Direction / content | Candidate | Notes |
| --- | --- | --- |
| English → Persian | English–Persian Dictionary v3.1 | 164,524 entries, raw UTF-8 TSV and StarDict builds, MIT license. Its project says 7,016 frequent definitions were rewritten with AI and have not been reviewed by a human Persian editor, so label the source and allow corrections. |
| Persian → English | SoheilDict `fa-en` | 27,861 headwords in its published source summary, with inflections and lookup normalization. Its dictionary data is CC BY-SA 4.0; retain attribution and the applicable share-alike terms. |
| English definitions / lexical metadata | SoheilDict `en-en` or a curated Wiktionary/Wiktextract subset | Useful for English meanings, forms, pronunciation and lexical relations. Preserve source-level licensing and attribution. Do not bundle the full all-language Kaikki raw dump: its compressed file is listed at about 2.9 GB. |

These are candidates for a first useful release, not a claim that all three already share one compatible license. Before redistributing a combined database, keep each source in a separate table/package, include its exact license and credits, and check the source's current terms. The updater can still install the sources as one versioned bundle while retaining their separate metadata.

## Local format

Use SQLite for the app's query database so the shipped lookup stays small and needs no server. Keep source provenance with each entry. A practical initial schema is:

```sql
CREATE TABLE entries (
  entry_id INTEGER PRIMARY KEY,
  headword TEXT NOT NULL,
  normalized TEXT NOT NULL,
  direction TEXT NOT NULL CHECK(direction IN ('en-fa','fa-en')),
  meaning TEXT NOT NULL,
  part_of_speech TEXT,
  pronunciation_ipa TEXT,
  synonyms TEXT,
  source_id TEXT NOT NULL REFERENCES sources(source_id)
);
CREATE INDEX entries_lookup ON entries(direction, normalized, entry_id);
```

Do not copy audio into the baseline package. Store IPA first and add an audio file only when its individual license and redistribution terms are recorded. This keeps the initial package small and avoids treating every audio file as if it had the dictionary text's license.

The repository includes a standard-library packager at `tools/build_dictionary.py`. It takes a normalized entries TSV and a source/license TSV, writes the SQLite schema used by the app, records the data version, and runs SQLite's integrity check. Example input headers are in `data/entries.example.tsv` and `data/sources.example.tsv`. For a package and manifest:

```powershell
python tools/build_dictionary.py --entries data/entries.tsv --sources data/sources.tsv --output dist/dictionary-2.sqlite3 --version 2 --manifest-out dist/manifest.json --download-url https://YOUR-TRUSTED-RELEASE/dictionary-2.sqlite3
```

The command creates artifacts only; it does not publish them. The runtime update button remains gated until a project-controlled release URL or pinned signing key is selected.

## Future update hardening

For stronger update authentication, the project can publish a signed manifest and pin its Ed25519 public key in the app. Do not let Settings choose an arbitrary manifest URL. Keep the matching private key outside this repository and user devices. The manifest should carry a monotonically increasing data version, publication date, download URL, byte size, SHA-256, schema version, source list, and license/credit file names.

When signed manifests are added, verify the signature before following the package URL. Require HTTPS, a bounded package size, exact byte count and SHA-256, a supported schema version, and a newer data version. Download to a temporary versioned path, then validate the package and activate it only after those checks. If any check fails, keep the currently active package and show a short error in Settings. Keep one previous package for rollback.

## References reviewed

- English–Persian Dictionary v3.1 project page and its license/quality notes: <https://shahabahreini.github.io/English-Persian-Dictionary/>
- SoheilDict source summary, formats and dictionary-specific licenses: <https://pkg.go.dev/github.com/ardeshirj/soheildict>
- Kaikki/Wiktextract raw data sizes and update cadence: <https://kaikki.org/dictionary/rawdata.html>
