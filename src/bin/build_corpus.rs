use rusqlite::{params, Connection, Result};
use std::collections::HashMap;
use std::error::Error;

const DB_NAME: &str = "dictionary.db";
const DICT_URL: &str = "https://raw.githubusercontent.com/matthewreagan/WebstersEnglishDictionary/master/dictionary.json";
const GAMES_URL: &str = "https://raw.githubusercontent.com/leandromunoz/top-video-games/main/top_games_cleaned.csv";

fn sanitize_token(token: &str) -> String {
    token.trim().to_lowercase()
}

fn init_database() -> Result<Connection> {
    let conn = Connection::open(DB_NAME)?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS corpus (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            word TEXT UNIQUE NOT NULL,
            definition TEXT NOT NULL,
            length INTEGER NOT NULL
         );",
        [],
    )?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_len ON corpus(length);", [])?;
    Ok(conn)
}

fn scrape_dictionary(conn: &mut Connection) -> Result<(), Box<dyn Error>> {
    println!("Fetching FOSS dictionary data stream...");
    let response = reqwest::blocking::get(DICT_URL)?.json::<HashMap<String, String>>()?;

    let tx = conn.transaction()?;
    println!("Processing and inserting dictionary records...");

    {
        let mut stmt = tx.prepare("INSERT OR IGNORE INTO corpus (word, definition, length) VALUES (?, ?, ?);")?;
        for (raw_word, raw_def) in response {
            let word = sanitize_token(&raw_word);
            let length = word.len();
            let filtered_def = clean_definition(&raw_def);

            if length >= 4 && length <= 15 && !filtered_def.is_empty() {
               stmt.execute(params![word, filtered_def, length])?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}

fn scrape_games(conn: &mut Connection) -> Result<(), Box<dyn Error>> {
    println!("Fetching classic video games dataset...");
    let response = reqwest::blocking::get(GAMES_URL)?.text()?;

    let mut rdr = csv::Reader::from_reader(response.as_bytes());
    let tx = conn.transaction()?;

    println!("Processing and merging video game titles...");
    {
        let mut stmt = tx.prepare("INSERT OR IGNORE INTO corpus (word, definition, length) VALUES (?, ?, ?);")?;
        for result in rdr.records() {
            let record = result?;
            if record.len() < 2 { continue; }

            let title = sanitize_token(&record[0]);
            let summary = record[1].trim();
            let length = title.len();

            if length >= 3 && length <= 25 && !summary.is_empty() {
                let structured_def = format!("[Video Game Classic] - {}", summary);
                stmt.execute(params![title, structured_def, length])?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}

fn clean_definition(raw_def: &str) -> String {
    // Replace newlines, tabs, and carriage returns with clean spaces
    let flat = raw_def.replace('\n', " ").replace('\r', " ").replace('\t', " ");

    // Normalize any accidental double-spaces caused by the flatten
    let cleaned = flat.split_whitespace().collect::<Vec<&str>>().join(" ");

    // Strategy A: Find the first period using character-based counting
    if let Some((char_idx, _)) = cleaned.chars().enumerate().find(|&(_, c)| c == '.') {
        if char_idx > 10 {
            // Take characters up to the period (inclusive) and collect back to String
            return cleaned.chars().take(char_idx + 1).collect();
        }
    }

    // Strategy B: Hard character count ceiling fallback
    if cleaned.chars().count() > 120 {
        let mut truncated: String = cleaned.chars().take(117).collect();
        truncated.push_str("...");
        return truncated;
    }

    cleaned
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("Initializing Rust-fu Data Pipeline...");
    let mut conn = init_database()?;

    scrape_dictionary(&mut conn)?;
    scrape_games(&mut conn)?;

    println!("Database compilation successful: {}", DB_NAME);
    Ok(())
}
