use log::{debug, info, warn, error};
use memmap2::{Mmap, MmapOptions};
use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

pub struct MmapLoader {
    mmap: Option<Mmap>,
    file_size: usize,
    load_time: Option<std::time::Duration>,
    file_path: Option<String>,
}

impl MmapLoader {
    pub fn new() -> Self {
        debug!("Creating new MmapLoader instance");
        MmapLoader {
            mmap: None,
            file_size: 0,
            load_time: None,
            file_path: None,
        }
    }

    pub fn load_file(&mut self, path: &str) -> Result<(), MmapError> {
        let start_time = Instant::now();
        info!("Starting memory map load for file: {}", path);

        let file_result = File::open(path);
        if file_result.is_err() {
            error!("Failed to open file: {} - {:?}", path, file_result.err());
            return Err(MmapError::IoError(file_result.err().unwrap()));
        }
        
        let file = file_result.unwrap();
        debug!("File opened successfully: {}", path);

        let metadata_result = file.metadata();
        if metadata_result.is_err() {
            error!("Failed to get file metadata: {} - {:?}", path, metadata_result.err());
            return Err(MmapError::IoError(metadata_result.err().unwrap()));
        }
        
        let metadata = metadata_result.unwrap();
        self.file_size = metadata.len() as usize;
        debug!("File size: {} bytes ({} KB, {} MB)", 
               self.file_size, 
               self.file_size / 1024, 
               self.file_size / (1024 * 1024));

        if self.file_size == 0 {
            warn!("File is empty: {}", path);
            return Err(MmapError::EmptyFile);
        }

        let mmap_result = unsafe { MmapOptions::new().map(&file) };
        if mmap_result.is_err() {
            error!("Failed to map file to memory: {} - {:?}", path, mmap_result.err());
            return Err(MmapError::IoError(mmap_result.err().unwrap()));
        }

        self.mmap = Some(mmap_result.unwrap());
        self.file_path = Some(path.to_string());
        self.load_time = Some(start_time.elapsed());

        let elapsed = self.load_time.unwrap();
        info!("Successfully loaded memory map for '{}' in {:?} ({} bytes mapped)", 
              path, elapsed, self.file_size);

        Ok(())
    }

    pub fn is_loaded(&self) -> bool {
        let loaded = self.mmap.is_some();
        debug!("MmapLoader is_loaded: {} (file: {:?})", loaded, self.file_path);
        loaded
    }

    pub fn file_size(&self) -> usize {
        self.file_size
    }

    pub fn load_time(&self) -> Option<std::time::Duration> {
        self.load_time
    }

    pub fn file_path(&self) -> Option<&str> {
        self.file_path.as_deref()
    }

    pub fn get_slice(&self) -> Option<&[u8]> {
        let slice = self.mmap.as_ref().map(|m| m.as_slice());
        if let Some(s) = slice {
            debug!("Getting slice: {} bytes available", s.len());
        } else {
            debug!("Getting slice: mmap not loaded");
        }
        slice
    }

    pub fn get_u32(&self, offset: usize) -> Option<u32> {
        if let Some(mmap) = &self.mmap {
            if offset + 4 <= mmap.len() {
                let bytes = &mmap[offset..offset + 4];
                let result = u32::from_le_bytes(bytes.try_into().unwrap());
                debug!("get_u32 at offset {}: {}", offset, result);
                return Some(result);
            } else {
                warn!("get_u32 out of bounds: offset={}, len={}", offset, mmap.len());
            }
        } else {
            warn!("get_u32 called but mmap not loaded");
        }
        None
    }

    pub fn get_u64(&self, offset: usize) -> Option<u64> {
        if let Some(mmap) = &self.mmap {
            if offset + 8 <= mmap.len() {
                let bytes = &mmap[offset..offset + 8];
                let result = u64::from_le_bytes(bytes.try_into().unwrap());
                debug!("get_u64 at offset {}: {}", offset, result);
                return Some(result);
            } else {
                warn!("get_u64 out of bounds: offset={}, len={}", offset, mmap.len());
            }
        } else {
            warn!("get_u64 called but mmap not loaded");
        }
        None
    }

    pub fn get_str(&self, offset: usize, length: usize) -> Option<&str> {
        if let Some(mmap) = &self.mmap {
            if offset + length <= mmap.len() {
                let bytes = &mmap[offset..offset + length];
                match std::str::from_utf8(bytes) {
                    Ok(s) => {
                        debug!("get_str at offset {} (len {}): '{}'", offset, length, s);
                        return Some(s);
                    }
                    Err(e) => {
                        warn!("get_str UTF-8 decode error at offset {}: {}", offset, e);
                    }
                }
            } else {
                warn!("get_str out of bounds: offset={}, len={}, mmap_len={}", 
                      offset, length, mmap.len());
            }
        } else {
            warn!("get_str called but mmap not loaded");
        }
        None
    }

    pub fn stats(&self) -> String {
        format!(
            "MmapLoader Stats:\n  File: {:?}\n  Loaded: {}\n  Size: {} bytes\n  Load Time: {:?}",
            self.file_path,
            self.is_loaded(),
            self.file_size,
            self.load_time
        )
    }
}

impl Drop for MmapLoader {
    fn drop(&mut self) {
        info!("MmapLoader dropping - file: {:?}, size: {} bytes", 
              self.file_path, self.file_size);
    }
}

#[derive(Debug)]
pub enum MmapError {
    IoError(std::io::Error),
    EmptyFile,
}

impl From<std::io::Error> for MmapError {
    fn from(err: std::io::Error) -> Self {
        MmapError::IoError(err)
    }
}

impl std::fmt::Display for MmapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MmapError::IoError(e) => write!(f, "IO error: {}", e),
            MmapError::EmptyFile => write!(f, "Empty file"),
        }
    }
}

impl std::error::Error for MmapError {}

pub struct LazyLoader<T> {
    loader: Box<dyn FnOnce() -> Result<T, Box<dyn std::error::Error>> + Send + Sync>,
    data: Option<T>,
    load_time: Option<std::time::Duration>,
    name: &'static str,
}

impl<T> LazyLoader<T> {
    pub fn new<F>(name: &'static str, loader: F) -> Self
    where
        F: FnOnce() -> Result<T, Box<dyn std::error::Error>> + Send + Sync + 'static,
    {
        debug!("Creating LazyLoader: {}", name);
        LazyLoader {
            loader: Box::new(loader),
            data: None,
            load_time: None,
            name,
        }
    }

    pub fn get(&mut self) -> Result<&T, Box<dyn std::error::Error>> {
        if self.data.is_none() {
            info!("LazyLoader '{}' - starting lazy load", self.name);
            let start_time = Instant::now();
            
            let loader = std::mem::replace(&mut self.loader, Box::new(|| unreachable!()));
            let result = loader();
            
            match &result {
                Ok(_) => {
                    self.load_time = Some(start_time.elapsed());
                    info!("LazyLoader '{}' - load completed in {:?}", 
                          self.name, self.load_time.unwrap());
                }
                Err(e) => {
                    error!("LazyLoader '{}' - load failed: {}", self.name, e);
                }
            }
            
            self.data = Some(result?);
        } else {
            debug!("LazyLoader '{}' - returning cached data", self.name);
        }
        Ok(self.data.as_ref().unwrap())
    }

    pub fn is_loaded(&self) -> bool {
        let loaded = self.data.is_some();
        debug!("LazyLoader '{}' is_loaded: {}", self.name, loaded);
        loaded
    }

    pub fn load_time(&self) -> Option<std::time::Duration> {
        self.load_time
    }
}

pub struct MemoryMappedDict {
    mmap_loader: MmapLoader,
    header: Option<DictHeader>,
    lookup_count: std::sync::atomic::AtomicUsize,
    hit_count: std::sync::atomic::AtomicUsize,
}

#[derive(Debug)]
struct DictHeader {
    magic: [u8; 4],
    version: u32,
    word_count: u32,
    index_offset: u32,
    data_offset: u32,
}

impl MemoryMappedDict {
    pub fn new() -> Self {
        debug!("Creating MemoryMappedDict instance");
        MemoryMappedDict {
            mmap_loader: MmapLoader::new(),
            header: None,
            lookup_count: std::sync::atomic::AtomicUsize::new(0),
            hit_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub fn load(&mut self, path: &str) -> Result<(), MmapError> {
        info!("MemoryMappedDict loading from: {}", path);
        let start_time = Instant::now();

        self.mmap_loader.load_file(path)?;

        if let Some(slice) = self.mmap_loader.get_slice() {
            if slice.len() >= 20 {
                let magic = slice[0..4].try_into().unwrap();
                if magic == *b"SPYD" {
                    let version = u32::from_le_bytes(slice[4..8].try_into().unwrap());
                    let word_count = u32::from_le_bytes(slice[8..12].try_into().unwrap());
                    let index_offset = u32::from_le_bytes(slice[12..16].try_into().unwrap());
                    let data_offset = u32::from_le_bytes(slice[16..20].try_into().unwrap());
                    
                    self.header = Some(DictHeader {
                        magic,
                        version,
                        word_count,
                        index_offset,
                        data_offset,
                    });

                    info!("MemoryMappedDict header parsed: magic=SPYD, version={}, word_count={}", 
                          version, word_count);
                } else {
                    warn!("MemoryMappedDict invalid magic bytes: {:?}", magic);
                }
            } else {
                warn!("MemoryMappedDict file too small for header: {} bytes", slice.len());
            }
        }

        let elapsed = start_time.elapsed();
        info!("MemoryMappedDict load completed in {:?}", elapsed);
        
        Ok(())
    }

    pub fn lookup(&self, pinyin: &str) -> Vec<String> {
        self.lookup_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let start_time = Instant::now();
        
        let mut results = Vec::new();
        
        if let (Some(header), Some(slice)) = (&self.header, self.mmap_loader.get_slice()) {
            let index_size = header.data_offset - header.index_offset;
            let index_slice = &slice[header.index_offset as usize..header.data_offset as usize];
            
            let hash = self.hash_pinyin(pinyin);
            let bucket_idx = (hash % (index_size / 8)) as usize;
            let entry_offset = bucket_idx * 8;
            
            if entry_offset + 8 <= index_slice.len() {
                let word_offset = u32::from_le_bytes(index_slice[entry_offset..entry_offset+4].try_into().unwrap());
                let word_count = u32::from_le_bytes(index_slice[entry_offset+4..entry_offset+8].try_into().unwrap());
                
                let data_start = header.data_offset as usize + word_offset as usize;
                let mut offset = data_start;
                
                for _ in 0..word_count {
                    if offset + 4 > slice.len() {
                        warn!("MemoryMappedDict lookup: word length out of bounds");
                        break;
                    }
                    
                    let word_len = u32::from_le_bytes(slice[offset..offset+4].try_into().unwrap());
                    offset += 4;
                    
                    if offset + word_len as usize > slice.len() {
                        warn!("MemoryMappedDict lookup: word data out of bounds");
                        break;
                    }
                    
                    if let Some(word) = std::str::from_utf8(&slice[offset..offset + word_len as usize]).ok() {
                        results.push(word.to_string());
                    }
                    
                    offset += word_len as usize;
                }
                
                if !results.is_empty() {
                    self.hit_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            } else {
                debug!("MemoryMappedDict lookup: entry offset out of bounds");
            }
        } else {
            debug!("MemoryMappedDict lookup: header or mmap not loaded");
        }

        let elapsed = start_time.elapsed();
        debug!("MemoryMappedDict lookup '{}' completed in {:?} - {} results", 
               pinyin, elapsed, results.len());

        results
    }

    fn hash_pinyin(&self, pinyin: &str) -> u64 {
        let mut hash: u64 = 5381;
        for c in pinyin.chars() {
            hash = ((hash << 5).wrapping_add(hash)) + c as u64;
        }
        hash
    }

    pub fn stats(&self) -> String {
        let lookups = self.lookup_count.load(std::sync::atomic::Ordering::Relaxed);
        let hits = self.hit_count.load(std::sync::atomic::Ordering::Relaxed);
        let hit_rate = if lookups > 0 { (hits as f64 / lookups as f64) * 100.0 } else { 0.0 };
        
        format!(
            "MemoryMappedDict Stats:\n{}  Lookups: {}\n  Hits: {}\n  Hit Rate: {:.2}%",
            self.mmap_loader.stats(),
            lookups,
            hits,
            hit_rate
        )
    }
}

pub type SharedDict = Arc<std::sync::RwLock<MemoryMappedDict>>;
