#!/usr/bin/env python3
"""Build a versioned LingoLumia SQLite package from normalized UTF-8 TSV files."""

import argparse
import csv
import hashlib
import json
import os
import sqlite3
import tempfile
import unicodedata
from pathlib import Path

SCHEMA_VERSION = 1
ENTRY_FIELDS = {
    "headword",
    "direction",
    "meaning",
    "part_of_speech",
    "pronunciation_ipa",
    "synonyms",
    "source_id",
}
SOURCE_FIELDS = {"source_id", "source_name", "license", "attribution"}


def normalize(value: str) -> str:
    value = unicodedata.normalize("NFC", value)
    value = value.translate(str.maketrans({"ك": "ک", "ي": "ی", "ى": "ی", "ـ": ""}))
    value = "".join(
        char
        for char in value
        if not ("\u064b" <= char <= "\u065f" or char == "\u0670")
    )
    value = value.translate(str.maketrans("۰۱۲۳۴۵۶۷۸۹٠١٢٣٤٥٦٧٨٩", "01234567890123456789"))
    return value.strip().lower()


def read_tsv(path: Path, required: set[str]) -> list[dict[str, str]]:
    with path.open("r", encoding="utf-8-sig", newline="") as stream:
        reader = csv.DictReader(stream, delimiter="\t")
        actual = set(reader.fieldnames or [])
        missing = required - actual
        if missing:
            raise ValueError(f"{path}: missing columns: {', '.join(sorted(missing))}")
        return [{key: (value or "").strip() for key, value in row.items()} for row in reader]


def build(args: argparse.Namespace) -> None:
    sources = read_tsv(args.sources, SOURCE_FIELDS)
    entries = read_tsv(args.entries, ENTRY_FIELDS)
    source_ids = {row["source_id"] for row in sources}
    if not sources or not entries:
        raise ValueError("sources and entries must both contain at least one row")
    if any(not row["source_id"] or not row["source_name"] or not row["license"] for row in sources):
        raise ValueError("every source needs an id, name, and license")
    for row in entries:
        if row["direction"] not in {"en-fa", "fa-en"}:
            raise ValueError(f"unsupported direction for {row['headword']!r}")
        if not row["headword"] or not row["meaning"] or row["source_id"] not in source_ids:
            raise ValueError(f"incomplete entry or unknown source: {row['headword']!r}")

    args.output.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary_name = tempfile.mkstemp(prefix="lingolumia-", suffix=".sqlite3", dir=args.output.parent)
    os.close(fd)
    temporary = Path(temporary_name)
    try:
        with sqlite3.connect(temporary) as db:
            db.executescript(
                "PRAGMA journal_mode=DELETE;"
                "CREATE TABLE sources (source_id TEXT PRIMARY KEY, source_name TEXT NOT NULL,"
                " license TEXT NOT NULL, attribution TEXT NOT NULL DEFAULT '');"
                "CREATE TABLE entries (entry_id INTEGER PRIMARY KEY, headword TEXT NOT NULL,"
                " normalized TEXT NOT NULL, direction TEXT NOT NULL CHECK(direction IN ('en-fa','fa-en')),"
                " meaning TEXT NOT NULL, part_of_speech TEXT, pronunciation_ipa TEXT, synonyms TEXT,"
                " source_id TEXT NOT NULL REFERENCES sources(source_id));"
                "CREATE INDEX entries_lookup ON entries(direction, normalized, entry_id);"
                "CREATE TABLE metadata (key TEXT PRIMARY KEY, value TEXT NOT NULL);"
            )
            db.executemany(
                "INSERT INTO sources(source_id,source_name,license,attribution) VALUES (?,?,?,?)",
                [(row["source_id"], row["source_name"], row["license"], row["attribution"]) for row in sources],
            )
            db.executemany(
                "INSERT INTO entries(headword,normalized,direction,meaning,part_of_speech,"
                "pronunciation_ipa,synonyms,source_id) VALUES (?,?,?,?,?,?,?,?)",
                [
                    (
                        row["headword"], normalize(row["headword"]), row["direction"], row["meaning"],
                        row["part_of_speech"] or None, row["pronunciation_ipa"] or None,
                        row["synonyms"] or None, row["source_id"],
                    )
                    for row in entries
                ],
            )
            db.executemany(
                "INSERT INTO metadata(key,value) VALUES (?,?)",
                [("data_version", str(args.version)), ("schema_version", str(SCHEMA_VERSION))],
            )
            db.execute(f"PRAGMA user_version={SCHEMA_VERSION}")
            check = db.execute("PRAGMA quick_check").fetchone()[0]
            if check != "ok":
                raise ValueError(f"SQLite integrity check failed: {check}")
        os.replace(temporary, args.output)
    finally:
        if temporary.exists():
            temporary.unlink()

    if args.manifest_out:
        if not args.download_url.startswith("https://"):
            raise ValueError("--download-url must start with https:// when writing a manifest")
        payload = args.output.read_bytes()
        manifest = {
            "version": args.version,
            "schema_version": SCHEMA_VERSION,
            "database_url": args.download_url,
            "size_bytes": len(payload),
            "sha256": hashlib.sha256(payload).hexdigest(),
            "sources": sources,
        }
        args.manifest_out.parent.mkdir(parents=True, exist_ok=True)
        args.manifest_out.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--entries", type=Path, required=True, help="normalized entries TSV")
    parser.add_argument("--sources", type=Path, required=True, help="source/license TSV")
    parser.add_argument("--output", type=Path, required=True, help="versioned SQLite output")
    parser.add_argument("--version", type=int, required=True, help="monotonically increasing data version")
    parser.add_argument("--manifest-out", type=Path, help="optional JSON manifest output")
    parser.add_argument("--download-url", default="", help="HTTPS URL used in the manifest")
    args = parser.parse_args()
    if args.version < 1:
        parser.error("--version must be at least 1")
    try:
        build(args)
    except (OSError, sqlite3.Error, ValueError) as error:
        parser.exit(1, f"build failed: {error}\n")
    print(f"Built {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
