use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

pub struct DictBuilder {
    words: HashMap<String, Vec<String>>,
}

impl DictBuilder {
    pub fn new() -> Self {
        DictBuilder {
            words: HashMap::new(),
        }
    }

    pub fn add_word(&mut self, pinyin: &str, word: &str) {
        self.words
            .entry(pinyin.to_string())
            .or_insert_with(Vec::new)
            .push(word.to_string());
    }

    pub fn load_from_file(&mut self, path: &str) -> Result<(), std::io::Error> {
        let content = fs::read_to_string(path)?;
        
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 2 {
                let word = parts[0].trim();
                let pinyin = parts[1].trim().to_lowercase().replace(" ", "").replace("'", "");
                self.add_word(&pinyin, word);
            }
        }
        
        Ok(())
    }

    pub fn build(&self, output_path: &str) -> Result<(), std::io::Error> {
        let file = File::create(output_path)?;
        let mut writer = BufWriter::new(file);
        
        let magic = *b"SPYD";
        let version: u32 = 1;
        let word_count: u32 = self.words.len() as u32;
        
        let index_size = (self.words.len() * 8) as u32;
        let index_offset: u32 = 20;
        let data_offset = index_offset + index_size;
        
        writer.write_all(&magic)?;
        writer.write_all(&version.to_le_bytes())?;
        writer.write_all(&word_count.to_le_bytes())?;
        writer.write_all(&index_offset.to_le_bytes())?;
        writer.write_all(&data_offset.to_le_bytes())?;
        
        let mut data_offset_map: HashMap<String, (u32, u32)> = HashMap::new();
        let mut data_buffer = Vec::new();
        
        for (pinyin, words) in &self.words {
            let start_offset = data_buffer.len() as u32;
            let word_count = words.len() as u32;
            
            for word in words {
                let word_len = word.len() as u32;
                data_buffer.extend_from_slice(&word_len.to_le_bytes());
                data_buffer.extend_from_slice(word.as_bytes());
            }
            
            data_offset_map.insert(pinyin.clone(), (start_offset, word_count));
        }
        
        for (pinyin, (offset, count)) in &self.words {
            let hash = self.hash_pinyin(pinyin);
            let bucket_idx = (hash % (self.words.len() as u64)) as usize;
            let entry_offset = bucket_idx * 8;
            
            let padding_size = entry_offset as i64 - writer.stream_position()? as i64;
            if padding_size > 0 {
                writer.write_all(&vec![0u8; padding_size as usize])?;
            }
            
            writer.write_all(&offset.to_le_bytes())?;
            writer.write_all(&count.to_le_bytes())?;
        }
        
        let padding_size = data_offset as i64 - writer.stream_position()? as i64;
        if padding_size > 0 {
            writer.write_all(&vec![0u8; padding_size as usize])?;
        }
        
        writer.write_all(&data_buffer)?;
        
        Ok(())
    }

    fn hash_pinyin(&self, pinyin: &str) -> u64 {
        let mut hash: u64 = 5381;
        for c in pinyin.chars() {
            hash = ((hash << 5).wrapping_add(hash)) + c as u64;
        }
        hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dict_builder() {
        let mut builder = DictBuilder::new();
        builder.add_word("wo", "我");
        builder.add_word("wo", "窝");
        builder.add_word("ni", "你");
        
        builder.build("/tmp/test.spyd").unwrap();
        
        assert!(Path::new("/tmp/test.spyd").exists());
        fs::remove_file("/tmp/test.spyd").unwrap();
    }
}
