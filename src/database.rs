use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

pub const SCHEMA_VERSION: u32 = 1;

pub struct Entry {
    pub headword: String,
    pub meaning: String,
    pub part_of_speech: Option<String>,
    pub pronunciation: Option<String>,
    pub synonyms: Option<String>,
    pub source_name: String,
}

pub fn database_path(data_dir: &Path) -> PathBuf {
    let active = data_dir.join("active-version.txt");
    if let Ok(version) = std::fs::read_to_string(active) {
        let version = version.trim();
        if !version.is_empty() && version.bytes().all(|b| b.is_ascii_digit()) {
            let path = data_dir.join(format!("dictionary-{version}.sqlite3"));
            if path.is_file() {
                return path;
            }
        }
    }
    data_dir.join("dictionary-1.sqlite3")
}

pub fn ensure_database(data_dir: &Path) -> rusqlite::Result<PathBuf> {
    std::fs::create_dir_all(data_dir).map_err(|_| rusqlite::Error::InvalidPath(data_dir.into()))?;
    let path = database_path(data_dir);
    if !path.exists() {
        let connection = Connection::open(&path)?;
        create_schema(&connection)?;
        seed_starter_words(&connection)?;
        connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    }
    let active = data_dir.join("active-version.txt");
    if !active.exists() {
        std::fs::write(active, "1").map_err(|_| rusqlite::Error::InvalidPath(data_dir.into()))?;
    }
    Ok(path)
}

pub fn ensure_dictionary_version(data_dir: &Path, tsv: &[u8], source_version: &str) -> Result<PathBuf, String> {
    let version_key = source_version.trim_start_matches('v').chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '.' || *character == '-')
        .collect::<String>();
    if version_key.is_empty() { return Err("نسخهٔ منبع واژه‌نامه معتبر نیست.".into()); }
    let source_id = format!("english-persian-{version_key}");
    let current_path = database_path(data_dir);
    if current_path.is_file() {
        if current_source_version(&current_path).is_some_and(|current| !is_version_newer(source_version, &current)) {
            return Ok(current_path);
        }
        let connection = Connection::open_with_flags(
            &current_path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        ).map_err(|error| format!("بازکردن واژه‌نامه ناموفق بود: {error}"))?;
        let present: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM sources WHERE source_id=?1)", [&source_id], |row| row.get(0),
        ).map_err(|error| format!("خواندن فهرست منبع‌ها ناموفق بود: {error}"))?;
        if present { return Ok(current_path); }
    }

    let current_version = std::fs::read_to_string(data_dir.join("active-version.txt"))
        .ok().and_then(|value| value.trim().parse::<u32>().ok()).unwrap_or(1);
    let version = current_version.saturating_add(1);
    let final_path = data_dir.join(format!("dictionary-{version}.sqlite3"));
    let temporary_path = data_dir.join(format!("dictionary-{version}.partial.sqlite3"));
    if temporary_path.exists() { std::fs::remove_file(&temporary_path).map_err(|e| e.to_string())?; }

    let contents = std::str::from_utf8(tsv).map_err(|error| format!("فایل واژه‌نامه UTF-8 معتبر نیست: {error}"))?;
    let mut lines = contents.lines();
    let header = lines.next().unwrap_or_default().trim_start_matches('\u{feff}');
    if header != "headword\tdefinition\tsections\tstatus\talternate_forms" {
        return Err("ساختار فایل واژه‌نامهٔ انگلیسی‌ـ‌فارسی معتبر نیست.".into());
    }

    let result = (|| -> Result<usize, String> {
        let mut connection = Connection::open(&temporary_path).map_err(|e| e.to_string())?;
        create_schema(&connection).map_err(|e| e.to_string())?;
        seed_starter_words(&connection).map_err(|e| e.to_string())?;
        let transaction = connection.transaction().map_err(|e| e.to_string())?;
        transaction.execute(
            "INSERT OR IGNORE INTO sources(source_id,source_name,license,attribution)
             VALUES (?1,?2,'MIT',?3)",
            params![source_id, format!("English–Persian Dictionary {source_version}"), "Hossein1376 and Shahab Ahreini; https://shahabahreini.github.io/English-Persian-Dictionary/"],
        ).map_err(|e| e.to_string())?;
        let mut statement = transaction.prepare(
            "INSERT INTO entries(headword,normalized,direction,meaning,part_of_speech,synonyms,source_id)
             VALUES (?1,?2,'en-fa',?3,NULL,?4,?5)",
        ).map_err(|e| e.to_string())?;
        let mut count = 0usize;
        for line in lines {
            let fields = line.split('\t').collect::<Vec<_>>();
            if fields.len() != 5 { return Err(format!("ردیف {} فایل واژه‌نامه ۵ ستون ندارد.", count + 2)); }
            let headword = fields[0].trim();
            let meaning = fields[1].trim();
            if headword.is_empty() || meaning.is_empty() { continue; }
            let alternates = fields[4].trim();
            statement.execute(params![headword, normalize(headword), meaning,
                (!alternates.is_empty()).then_some(alternates), source_id])
                .map_err(|e| e.to_string())?;
            count += 1;
        }
        drop(statement);
        transaction.execute("INSERT OR REPLACE INTO metadata(key,value) VALUES ('data_version',?1)", [version_key.as_str()])
            .map_err(|e| e.to_string())?;
        transaction.execute("INSERT OR REPLACE INTO metadata(key,value) VALUES ('source_version',?1)", [source_version])
            .map_err(|e| e.to_string())?;
        transaction.commit().map_err(|e| e.to_string())?;
        connection.pragma_update(None, "user_version", SCHEMA_VERSION).map_err(|e| e.to_string())?;
        Ok(count)
    })();

    let count = match result {
        Ok(count) if count >= 100_000 => count,
        Ok(count) => {
            let _ = std::fs::remove_file(&temporary_path);
            return Err(format!("فقط {count} مدخل از فایل خوانده شد؛ واژه‌نامه فعال نشد."));
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary_path);
            return Err(error);
        }
    };
    validate_database(&temporary_path)?;
    std::fs::rename(&temporary_path, &final_path).map_err(|e| e.to_string())?;
    let active_tmp = data_dir.join("active-version.txt.tmp");
    std::fs::write(&active_tmp, version.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&active_tmp, data_dir.join("active-version.txt")).map_err(|e| e.to_string())?;
    let _ = count;
    Ok(final_path)
}

pub fn current_source_version(path: &Path) -> Option<String> {
    let connection = Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ).ok()?;
    connection.query_row("SELECT value FROM metadata WHERE key='source_version'", [], |row| row.get(0)).ok()
}

pub fn is_version_newer(candidate: &str, current: &str) -> bool {
    let numbers = |version: &str| version.trim_start_matches('v')
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<u64>().unwrap_or(0))
        .collect::<Vec<_>>();
    numbers(candidate) > numbers(current)
}

pub fn create_schema(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute_batch(
        "PRAGMA journal_mode=DELETE;
         CREATE TABLE IF NOT EXISTS sources (
           source_id TEXT PRIMARY KEY,
           source_name TEXT NOT NULL,
           license TEXT NOT NULL,
           attribution TEXT NOT NULL DEFAULT ''
         );
         CREATE TABLE IF NOT EXISTS entries (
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
         CREATE INDEX IF NOT EXISTS entries_lookup
           ON entries(direction, normalized, entry_id);
         CREATE TABLE IF NOT EXISTS metadata (
           key TEXT PRIMARY KEY,
           value TEXT NOT NULL
         );",
    )
}

pub fn search(path: &Path, query: &str) -> rusqlite::Result<Vec<Entry>> {
    let normalized = normalize(query);
    if normalized.is_empty() {
        return Ok(Vec::new());
    }
    let direction = if query.chars().any(is_persian_char) { "fa-en" } else { "en-fa" };
    let connection = Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let mut statement = connection.prepare(
        "SELECT e.headword, e.meaning, e.part_of_speech, e.pronunciation_ipa,
                e.synonyms, s.source_name
         FROM entries e JOIN sources s ON s.source_id=e.source_id
         WHERE e.direction=?1 AND (e.normalized=?2 OR e.normalized LIKE ?3)
         ORDER BY CASE WHEN e.normalized=?2 THEN 0 ELSE 1 END, e.entry_id
         LIMIT 12",
    )?;
    let prefix = format!("{}%", normalized);
    let rows = statement.query_map(params![direction, normalized, prefix], |row| {
        Ok(Entry {
            headword: row.get(0)?,
            meaning: row.get(1)?,
            part_of_speech: row.get(2)?,
            pronunciation: row.get(3)?,
            synonyms: row.get(4)?,
            source_name: row.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn validate_database(path: &Path) -> Result<(), String> {
    let connection = Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| format!("باز کردن SQLite ناموفق بود: {e}"))?;
    let version: u32 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|e| format!("نسخهٔ پایگاه داده خوانده نشد: {e}"))?;
    if version != SCHEMA_VERSION {
        return Err(format!("نسخهٔ طرح دیتابیس پشتیبانی نمی‌شود: {version}"));
    }
    let integrity: String = connection
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|e| format!("بررسی سلامت SQLite شکست خورد: {e}"))?;
    if integrity != "ok" {
        return Err("فایل دیتابیس سالم نیست.".into());
    }
    let _: i64 = connection
        .query_row("SELECT COUNT(*) FROM entries", [], |row| row.get(0))
        .map_err(|e| format!("جدول واژه‌ها معتبر نیست: {e}"))?;
    Ok(())
}

pub fn normalize(input: &str) -> String {
    input
        .nfc()
        .flat_map(|c| match c {
            '\u{0643}' => vec!['\u{06a9}'],
            '\u{064a}' | '\u{0649}' => vec!['\u{06cc}'],
            '\u{0640}' => Vec::new(),
            '\u{064b}'..='\u{065f}' | '\u{0670}' => Vec::new(),
            '\u{0660}'..='\u{0669}' => vec![char::from_u32(c as u32 - 0x0660 + 0x30).unwrap()],
            '\u{06f0}'..='\u{06f9}' => vec![char::from_u32(c as u32 - 0x06f0 + 0x30).unwrap()],
            _ => c.to_lowercase().collect::<Vec<_>>(),
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

fn is_persian_char(c: char) -> bool {
    matches!(c as u32, 0x0600..=0x06ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff)
}

fn seed_starter_words(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT OR IGNORE INTO sources(source_id,source_name,license,attribution)
         VALUES ('lingolumia-starter','LingoLumia starter words','CC0-1.0','LingoLumia project')",
        [],
    )?;
    connection.execute(
        "INSERT OR REPLACE INTO metadata(key,value) VALUES ('data_version','1')",
        [],
    )?;
    let entries = [
        ("article", "مقاله", "noun", Some("ˈɑːrtɪkəl"), None),
        ("research", "پژوهش؛ تحقیق", "noun", Some("rɪˈsɜːrtʃ"), Some("study")),
        ("evidence", "شواهد؛ مدرک", "noun", Some("ˈevɪdəns"), Some("proof")),
        ("meaning", "معنی؛ مفهوم", "noun", Some("ˈmiːnɪŋ"), Some("sense")),
        ("translate", "ترجمه کردن", "verb", Some("trænzˈleɪt"), Some("render")),
        ("pronunciation", "تلفظ", "noun", Some("prəˌnʌnsiˈeɪʃən"), None),
        ("synonym", "مترادف", "noun", Some("ˈsɪnənɪm"), Some("equivalent")),
        ("select", "انتخاب کردن؛ برگزیدن", "verb", Some("sɪˈlekt"), Some("choose")),
        ("lightweight", "سبک؛ کم‌حجم", "adjective", Some("ˈlaɪtweɪt"), Some("compact")),
        ("update", "به‌روزرسانی کردن؛ به‌روزرسانی", "verb/noun", Some("ʌpˈdeɪt"), Some("refresh")),
        ("مقاله", "article", "اسم", None, None),
        ("پژوهش", "research; study", "اسم", None, Some("تحقیق")),
        ("شواهد", "evidence; proof", "اسم", None, Some("مدارک")),
        ("معنی", "meaning; sense", "اسم", None, Some("مفهوم")),
        ("ترجمه کردن", "translate; render", "فعل", None, None),
        ("تلفظ", "pronunciation", "اسم", None, None),
        ("مترادف", "synonym; equivalent", "اسم", None, None),
        ("انتخاب کردن", "select; choose", "فعل", None, Some("برگزیدن")),
        ("سبک", "lightweight; light", "صفت", None, Some("کم‌حجم")),
        ("به‌روزرسانی", "update; refresh", "اسم", None, Some("آپدیت")),
    ];
    let tx = connection.unchecked_transaction()?;
    for (word, meaning, pos, ipa, synonyms) in entries {
        tx.execute(
            "INSERT INTO entries(headword,normalized,direction,meaning,part_of_speech,
                                 pronunciation_ipa,synonyms,source_id)
             VALUES (?1,?2,?3,?4,?5,?6,?7,'lingolumia-starter')",
            params![word, normalize(word), if word.chars().any(is_persian_char) { "fa-en" } else { "en-fa" }, meaning, pos, ipa, synonyms],
        )?;
    }
    tx.commit()
}
