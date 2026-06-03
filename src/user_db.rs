use rusqlite::{params, Connection, Result};
use std::path::Path;

pub struct UserDb {
    conn: Connection,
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
                decay_factor REAL DEFAULT 1.0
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
        
        Ok(Self { conn })
    }
    
    pub fn record_selection(&self, word: &str, pinyin: &str) -> Result<()> {
        let now: i64 = self.get_current_timestamp()?;
        
        self.conn.execute(
            "INSERT INTO user_dict (word, pinyin, user_freq, last_hit_time, decay_factor)
             VALUES (?1, ?2, 1, ?3, 1.0)
             ON CONFLICT(word) DO UPDATE SET
                 user_freq = user_freq + 1,
                 last_hit_time = ?3,
                 decay_factor = 1.0",
            params![word, pinyin, now],
        )?;
        
        Ok(())
    }
    
    pub fn record_bigram(&self, prev_word: &str, curr_word: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO bigram_cache (prev_word, curr_word, count)
             VALUES (?1, ?2, 1)
             ON CONFLICT(prev_word, curr_word) DO UPDATE SET
                 count = count + 1",
            params![prev_word, curr_word],
        )?;
        
        Ok(())
    }
    
    pub fn get_user_frequency(&self, word: &str) -> Result<f64> {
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
            
            self.conn.execute(
                "UPDATE user_dict SET decay_factor = ?1 WHERE word = ?2",
                params![decay_factor, word],
            )?;
            
            Ok((user_freq as f64) * decay_factor)
        } else {
            Ok(0.0)
        }
    }
    
    pub fn get_bigram_count(&self, prev_word: &str, curr_word: &str) -> Result<i32> {
        let mut stmt = self.conn.prepare(
            "SELECT count FROM bigram_cache WHERE prev_word = ?1 AND curr_word = ?2"
        )?;
        
        let mut rows = stmt.query(params![prev_word, curr_word])?;
        
        if let Some(row) = rows.next()? {
            Ok(row.get(0)?)
        } else {
            Ok(0)
        }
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