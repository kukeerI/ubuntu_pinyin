use fst::{Map, Set};
use log::{debug, info, warn, error};
use memmap2::{Mmap, MmapOptions};
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

pub struct FstDict {
    mmap: Mmap,
    pinyin_index: HashMap<String, u32>,
}

impl FstDict {
    pub fn load(pinyin_path: &str, char_set_path: Option<&str>) -> Result<Self, Box<dyn std::error::Error>> {
        info!("FstDict::load() - Loading FST dictionary from: {}", pinyin_path);
        let start_time = std::time::Instant::now();

        let file = File::open(pinyin_path)?;
        let mmap = unsafe { MmapOptions::new().map(&file) }?;

        let mut pinyin_index = HashMap::new();
        
        // Check our custom format first
        if mmap.len() >= 8 && &mmap[0..4] == b"SPYF" {
            let version = u32::from_le_bytes(mmap[4..8].try_into()?);
            info!("FstDict::load() - Loading custom FST format v{}", version);
            
            let mut offset = 8;
            let count = u32::from_le_bytes(mmap[offset..offset+4].try_into()?);
            offset += 4;
            
            for _ in 0..count {
                if offset + 1 > mmap.len() {
                    break;
                }
                let pinyin_len = mmap[offset] as usize;
                offset += 1;
                
                if offset + pinyin_len + 4 > mmap.len() {
                    break;
                }
                
                let pinyin = String::from_utf8_lossy(&mmap[offset..offset+pinyin_len]).to_string();
                offset += pinyin_len;
                
                let weight = u32::from_le_bytes(mmap[offset..offset+4].try_into()?);
                offset += 4;
                
                pinyin_index.insert(pinyin, weight);
            }
        } else {
            // Try standard FST format
            info!("FstDict::load() - Trying standard FST format");
            return Err("Standard FST format not supported in this build".into());
        }

        info!("FstDict::load() - Loaded {} pinyin entries", pinyin_index.len());

        let elapsed = start_time.elapsed();
        info!("FstDict::load() - FST dictionary loaded in {:?}", elapsed);

        Ok(Self { mmap, pinyin_index })
    }

    pub fn lookup_prefix(&self, prefix: &str) -> Vec<(String, u32)> {
        let mut results = Vec::new();
        
        for (pinyin, weight) in &self.pinyin_index {
            if pinyin.starts_with(prefix) {
                results.push((pinyin.clone(), *weight));
            }
        }
        
        results.sort_by(|a, b| b.1.cmp(&a.1));
        results
    }

    pub fn get_weight(&self, pinyin: &str) -> Option<u32> {
        self.pinyin_index.get(pinyin).copied()
    }

    pub fn len(&self) -> usize {
        self.pinyin_index.len()
    }
}

pub struct BinaryWordMap {
    mmap: Mmap,
    pinyin_index: HashMap<String, (u32, u16)>,
}

impl BinaryWordMap {
    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        info!("BinaryWordMap::load() - Loading binary word map from: {}", path);
        let start_time = std::time::Instant::now();

        let file = File::open(path)?;
        let mmap = unsafe { MmapOptions::new().map(&file) }?;

        let mut pinyin_index = HashMap::new();
        let mut offset = 0;

        if offset + 4 > mmap.len() {
            return Err("Invalid binary word map: too short".into());
        }
        let count = u32::from_le_bytes(mmap[offset..offset+4].try_into()?);
        offset += 4;

        info!("BinaryWordMap::load() - Loading {} pinyin entries", count);

        for _ in 0..count {
            if offset + 1 > mmap.len() {
                break;
            }
            
            let pinyin_len = mmap[offset] as usize;
            offset += 1;

            if offset + pinyin_len > mmap.len() {
                break;
            }
            
            let pinyin = String::from_utf8_lossy(&mmap[offset..offset+pinyin_len]).to_string();
            offset += pinyin_len;

            if offset + 2 > mmap.len() {
                break;
            }
            
            let word_count = u16::from_le_bytes(mmap[offset..offset+2].try_into()?);
            offset += 2;

            pinyin_index.insert(pinyin, (offset as u32, word_count));
            
            for _ in 0..word_count {
                if offset + 1 > mmap.len() {
                    break;
                }
                let word_len = mmap[offset] as usize;
                offset += 1;
                
                if offset + word_len + 4 > mmap.len() {
                    break;
                }
                offset += word_len + 4;
            }
        }

        let elapsed = start_time.elapsed();
        info!("BinaryWordMap::load() - Loaded {} pinyin entries in {:?}", pinyin_index.len(), elapsed);

        Ok(Self { mmap, pinyin_index })
    }

    pub fn lookup(&self, pinyin: &str) -> Vec<(String, u32)> {
        let mut results = Vec::new();
        
        if let Some(&(offset, word_count)) = self.pinyin_index.get(pinyin) {
            let mut offset = offset as usize;
            
            for _ in 0..word_count {
                if offset + 1 > self.mmap.len() {
                    break;
                }
                
                let word_len = self.mmap[offset] as usize;
                offset += 1;
                
                if offset + word_len > self.mmap.len() {
                    break;
                }
                
                let word = String::from_utf8_lossy(&self.mmap[offset..offset+word_len]).to_string();
                offset += word_len;
                
                if offset + 4 > self.mmap.len() {
                    break;
                }
                
                let weight = u32::from_le_bytes(self.mmap[offset..offset+4].try_into().unwrap());
                offset += 4;
                
                results.push((word, weight));
            }
        }
        
        results.sort_by(|a, b| b.1.cmp(&a.1));
        results
    }

    pub fn contains_pinyin(&self, pinyin: &str) -> bool {
        self.pinyin_index.contains_key(pinyin)
    }

    pub fn len(&self) -> usize {
        self.pinyin_index.len()
    }
}

pub type SharedFstDict = Arc<std::sync::RwLock<FstDict>>;
pub type SharedWordMap = Arc<std::sync::RwLock<BinaryWordMap>>;
