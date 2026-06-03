use rusqlite::{params, Connection, Result};
use std::collections::HashMap;
use std::path::Path;

pub struct UserDb {
    conn: Connection,
    cache: HashMap<String, f64>,
    bigram_cache: HashMap<(String, String), i32>,
}

impl UserDb {
    pub fn new() -> Result<Self> {
        let home_dir = dirs::home_dir().unwrap_or_else(|| Path::new("/tmp").to_path_buf());
        let db_path = home_dir.join(".config").join("smart_pinyin").join("user_profile.db");
        
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        let conn = Connection::open(&db_path)?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS user_dict (
                word TEXT PRIMARY KEY,
                pinyin TEXT NOT NULL,
                user_freq INTEGER DEFAULT 1,
                last_hit_time INTEGER,
                decay_factor REAL DEFAULT 1.0,
                created_time INTEGER
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS bigram_cache (
                prev_word TEXT,
                curr_word TEXT,
                count INTEGER DEFAULT 1,
                PRIMARY KEY (prev_word, curr_word)
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS phrase_dict (
                phrase TEXT PRIMARY KEY,
                pinyin TEXT NOT NULL,
                user_freq INTEGER DEFAULT 1,
                last_hit_time INTEGER
            )",
            [],
        )?;
        
        Ok(Self { 
            conn, 
            cache: HashMap::new(),
            bigram_cache: HashMap::new(),
        })
    }
    
    pub fn record_selection(&self, word: &str, pinyin: &str) -> Result<()> {
        let now: i64 = self.get_current_timestamp()?;
        
        self.conn.execute(
            "INSERT INTO user_dict (word, pinyin, user_freq, last_hit_time, decay_factor, created_time)
             VALUES (?1, ?2, 1, ?3, 1.0, ?3)
             ON CONFLICT(word) DO UPDATE SET
                 user_freq = MIN(user_freq + 1, 1000),
                 last_hit_time = ?3,
                 decay_factor = MIN(decay_factor + 0.1, 2.0)",
            params![word, pinyin, now],
        )?;
        
        self.cache.insert(word.to_string(), 0.0);
        
        Ok(())
    }
    
    pub fn record_phrase(&self, phrase: &str, pinyin: &str) -> Result<()> {
        let now: i64 = self.get_current_timestamp()?;
        
        self.conn.execute(
            "INSERT INTO phrase_dict (phrase, pinyin, user_freq, last_hit_time)
             VALUES (?1, ?2, 1, ?3)
             ON CONFLICT(phrase) DO UPDATE SET
                 user_freq = MIN(user_freq + 1, 500),
                 last_hit_time = ?3",
            params![phrase, pinyin, now],
        )?;
        
        Ok(())
    }
    
    pub fn record_bigram(&self, prev_word: &str, curr_word: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO bigram_cache (prev_word, curr_word, count)
             VALUES (?1, ?2, 1)
             ON CONFLICT(prev_word, curr_word) DO UPDATE SET
                 count = MIN(count + 1, 500)",
            params![prev_word, curr_word],
        )?;
        
        self.bigram_cache.insert((prev_word.to_string(), curr_word.to_string()), 0);
        
        Ok(())
    }
    
    pub fn get_user_frequency(&self, word: &str) -> Result<f64> {
        if let Some(&cached) = self.cache.get(word) {
            if cached > 0.0 {
                return Ok(cached);
            }
        }
        
        let now: i64 = self.get_current_timestamp()?;
        
        let mut stmt = self.conn.prepare(
            "SELECT user_freq, last_hit_time, decay_factor FROM user_dict WHERE word = ?1"
        )?;
        
        let mut rows = stmt.query(params![word])?;
        
        if let Some(row) = rows.next()? {
            let user_freq: i32 = row.get(0)?;
            let last_hit: i64 = row.get(1)?;
            let mut decay_factor: f64 = row.get(2)?;
            
            let hours_since_hit = (now - last_hit) / 3600;
            decay_factor = self.apply_time_decay(decay_factor, hours_since_hit);
            
            let weighted_freq = (user_freq as f64) * decay_factor;
            
            if hours_since_hit < 24 {
                self.cache.insert(word.to_string(), weighted_freq);
            }
            
            self.conn.execute(
                "UPDATE user_dict SET decay_factor = ?1 WHERE word = ?2",
                params![decay_factor, word],
            )?;
            
            Ok(weighted_freq)
        } else {
            Ok(0.0)
        }
    }
    
    pub fn get_bigram_count(&self, prev_word: &str, curr_word: &str) -> Result<i32> {
        let key = (prev_word.to_string(), curr_word.to_string());
        
        if let Some(&cached) = self.bigram_cache.get(&key) {
            if cached > 0 {
                return Ok(cached);
            }
        }
        
        let mut stmt = self.conn.prepare(
            "SELECT count FROM bigram_cache WHERE prev_word = ?1 AND curr_word = ?2"
        )?;
        
        let mut rows = stmt.query(params![prev_word, curr_word])?;
        
        if let Some(row) = rows.next()? {
            let count: i32 = row.get(0)?;
            if count > 0 {
                self.bigram_cache.insert(key, count);
            }
            Ok(count)
        } else {
            Ok(0)
        }
    }
    
    pub fn lookup_phrases(&self, pinyin_prefix: &str) -> Result<Vec<(String, String, i32)>> {
        let mut stmt = self.conn.prepare(
            "SELECT phrase, pinyin, user_freq 
             FROM phrase_dict 
             WHERE pinyin LIKE ?1 || '%' 
             ORDER BY user_freq DESC 
             LIMIT 10"
        )?;
        
        let mut rows = stmt.query(params![pinyin_prefix])?;
        let mut result = Vec::new();
        
        while let Some(row) = rows.next()? {
            let phrase: String = row.get(0)?;
            let pinyin: String = row.get(1)?;
            let freq: i32 = row.get(2)?;
            result.push((phrase, pinyin, freq));
        }
        
        Ok(result)
    }
    
    fn apply_time_decay(&self, current_factor: f64, hours: i64) -> f64 {
        let half_life_hours = 168.0;
        let decay_ratio = 0.5f64.powf(hours as f64 / half_life_hours);
        current_factor * decay_ratio
    }
    
    fn get_current_timestamp(&self) -> Result<i64> {
        let mut stmt = self.conn.prepare("SELECT strftime('%s','now')")?;
        let mut rows = stmt.query([])?;
        
        if let Some(row) = rows.next()? {
            let ts: String = row.get(0)?;
            Ok(ts.parse()?)
        } else {
            Ok(0)
        }
    }
    
    pub fn clear_history(&self) -> Result<()> {
        self.conn.execute("DELETE FROM user_dict", [])?;
        self.conn.execute("DELETE FROM bigram_cache", [])?;
        Ok(())
    }
    
    pub fn get_top_words(&self, limit: usize) -> Result<Vec<(String, f64)>> {
        let now: i64 = self.get_current_timestamp()?;
        
        let mut stmt = self.conn.prepare(
            "SELECT word, user_freq * decay_factor as weighted_freq 
             FROM user_dict 
             ORDER BY weighted_freq DESC 
             LIMIT ?1"
        )?;
        
        let mut rows = stmt.query(params![limit])?;
        let mut result = Vec::new();
        
        while let Some(row) = rows.next()? {
            let word: String = row.get(0)?;
            let freq: f64 = row.get(1)?;
            result.push((word, freq));
        }
        
        Ok(result)
    }
}