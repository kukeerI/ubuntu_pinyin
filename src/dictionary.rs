use fst::{Map, MapBuilder};
use log::{debug, info, warn, error};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, RwLock};
use std::time::Instant;

use crate::mmap_loader::{MemoryMappedDict, MmapLoader};
use crate::fst_loader::{BinaryWordMap, FstDict, SharedFstDict, SharedWordMap};

#[derive(Debug, Clone)]
pub struct WordEntry {
    pub text: String,
    pub frequency: u32,
}

pub struct SystemDict {
    fst_map: Option<Map<&'static [u8]>>,
    word_data: HashMap<String, WordEntry>,
    pinyin_to_words: HashMap<String, Vec<String>>,
    initial_map: HashMap<char, Vec<String>>,
    mmap_dict: Arc<RwLock<MemoryMappedDict>>,
    fst_dict: Option<SharedFstDict>,
    word_map: Option<SharedWordMap>,
    lazy_loaded: bool,
}

lazy_static::lazy_static! {
    static ref PINYIN_LIST: Vec<&'static str> = vec![
        "a", "ai", "an", "ang", "ao",
        "ba", "bai", "ban", "bang", "bao", "bei", "ben", "beng", "bi", "bian", "biao", "bie", "bin", "bing", "bo", "bu",
        "ca", "cai", "can", "cang", "cao", "ce", "ceng", "cha", "chai", "chan", "chang", "chao", "che", "chen", "cheng", "chi", "chong", "chou", "chu", "chuai", "chuan", "chuang", "chui", "chun", "chuo", "ci", "cong", "cou", "cu", "cuan", "cui", "cun", "cuo",
        "da", "dai", "dan", "dang", "dao", "de", "deng", "di", "dian", "diao", "die", "ding", "diu", "dong", "dou", "du", "duan", "dui", "dun", "duo",
        "e", "ei", "en", "eng", "er",
        "fa", "fan", "fang", "fei", "fen", "feng", "fo", "fou", "fu",
        "ga", "gai", "gan", "gang", "gao", "ge", "gei", "gen", "geng", "gong", "gou", "gu", "gua", "guai", "guan", "guang", "gui", "gun", "guo",
        "ha", "hai", "han", "hang", "hao", "he", "hei", "hen", "heng", "hong", "hou", "hu", "hua", "huai", "huan", "huang", "hui", "hun", "huo",
        "ji", "jia", "jian", "jiang", "jiao", "jie", "jin", "jing", "jiong", "jiu", "ju", "juan", "jue", "jun",
        "ka", "kai", "kan", "kang", "kao", "ke", "ken", "keng", "kong", "kou", "ku", "kua", "kuai", "kuan", "kuang", "kui", "kun", "kuo",
        "la", "lai", "lan", "lang", "lao", "le", "lei", "leng", "li", "lia", "lian", "liang", "liao", "lie", "lin", "ling", "liu", "long", "lou", "lu", "lv", "luan", "lue", "lun", "luo",
        "ma", "mai", "man", "mang", "mao", "me", "mei", "men", "meng", "mi", "mian", "miao", "mie", "min", "ming", "miu", "mo", "mou", "mu",
        "na", "nai", "nan", "nang", "nao", "ne", "nei", "nen", "neng", "ni", "nian", "niang", "niao", "nie", "nin", "ning", "niu", "nong", "nu", "nv", "nuan", "nue", "nuo",
        "o", "ou",
        "pa", "pai", "pan", "pang", "pao", "pei", "pen", "peng", "pi", "pian", "piao", "pie", "pin", "ping", "po", "pou", "pu",
        "qi", "qia", "qian", "qiang", "qiao", "qie", "qin", "qing", "qiong", "qiu", "qu", "quan", "que", "qun",
        "ran", "rang", "rao", "re", "ren", "reng", "ri", "rong", "rou", "ru", "ruan", "rui", "run", "ruo",
        "sa", "sai", "san", "sang", "sao", "se", "sen", "seng", "sha", "shai", "shan", "shang", "shao", "she", "shen", "sheng", "shi", "shou", "shu", "shua", "shuai", "shuan", "shuang", "shui", "shun", "shuo", "si", "song", "sou", "su", "suan", "sui", "sun", "suo",
        "ta", "tai", "tan", "tang", "tao", "te", "teng", "ti", "tian", "tiao", "tie", "ting", "tong", "tou", "tu", "tuan", "tui", "tun", "tuo",
        "wa", "wai", "wan", "wang", "wei", "wen", "weng", "wo", "wu",
        "xi", "xia", "xian", "xiang", "xiao", "xie", "xin", "xing", "xiong", "xiu", "xu", "xuan", "xue", "xun",
        "ya", "yan", "yang", "yao", "ye", "yi", "yin", "ying", "yo", "yong", "you", "yu", "yuan", "yue", "yun",
        "za", "zai", "zan", "zang", "zao", "ze", "zei", "zen", "zeng", "zha", "zhai", "zhan", "zhang", "zhao", "zhe", "zhen", "zheng", "zhi", "zhong", "zhou", "zhu", "zhua", "zhuai", "zhuan", "zhuang", "zhui", "zhun", "zhuo", "zi", "zong", "zou", "zu", "zuan", "zui", "zun", "zuo",
    ];
    
    static ref INITIAL_MAP: HashMap<char, Vec<&'static str>> = {
        let mut map = HashMap::new();
        map.insert('a', vec!["a", "ai", "an", "ang", "ao"]);
        map.insert('b', vec!["ba", "bai", "ban", "bang", "bao", "bei", "ben", "beng", "bi", "bian", "biao", "bie", "bin", "bing", "bo", "bu"]);
        map.insert('c', vec!["ca", "cai", "can", "cang", "cao", "ce", "ceng", "ci", "cong", "cou", "cu", "cuan", "cui", "cun", "cuo"]);
        map.insert('d', vec!["da", "dai", "dan", "dang", "dao", "de", "deng", "di", "dian", "diao", "die", "ding", "diu", "dong", "dou", "du", "duan", "dui", "dun", "duo"]);
        map.insert('e', vec!["e", "ei", "en", "eng", "er"]);
        map.insert('f', vec!["fa", "fan", "fang", "fei", "fen", "feng", "fo", "fou", "fu"]);
        map.insert('g', vec!["ga", "gai", "gan", "gang", "gao", "ge", "gei", "gen", "geng", "gong", "gou", "gu", "gua", "guai", "guan", "guang", "gui", "gun", "guo"]);
        map.insert('h', vec!["ha", "hai", "han", "hang", "hao", "he", "hei", "hen", "heng", "hong", "hou", "hu", "hua", "huai", "huan", "huang", "hui", "hun", "huo"]);
        map.insert('j', vec!["ji", "jia", "jian", "jiang", "jiao", "jie", "jin", "jing", "jiong", "jiu", "ju", "juan", "jue", "jun"]);
        map.insert('k', vec!["ka", "kai", "kan", "kang", "kao", "ke", "ken", "keng", "kong", "kou", "ku", "kua", "kuai", "kuan", "kuang", "kui", "kun", "kuo"]);
        map.insert('l', vec!["la", "lai", "lan", "lang", "lao", "le", "lei", "leng", "li", "lia", "lian", "liang", "liao", "lie", "lin", "ling", "liu", "long", "lou", "lu", "lv", "luan", "lue", "lun", "luo"]);
        map.insert('m', vec!["ma", "mai", "man", "mang", "mao", "me", "mei", "men", "meng", "mi", "mian", "miao", "mie", "min", "ming", "miu", "mo", "mou", "mu"]);
        map.insert('n', vec!["na", "nai", "nan", "nang", "nao", "ne", "nei", "nen", "neng", "ni", "nian", "niang", "niao", "nie", "nin", "ning", "niu", "nong", "nu", "nv", "nuan", "nue", "nuo"]);
        map.insert('o', vec!["o", "ou"]);
        map.insert('p', vec!["pa", "pai", "pan", "pang", "pao", "pei", "pen", "peng", "pi", "pian", "piao", "pie", "pin", "ping", "po", "pou", "pu"]);
        map.insert('q', vec!["qi", "qia", "qian", "qiang", "qiao", "qie", "qin", "qing", "qiong", "qiu", "qu", "quan", "que", "qun"]);
        map.insert('r', vec!["ran", "rang", "rao", "re", "ren", "reng", "ri", "rong", "rou", "ru", "ruan", "rui", "run", "ruo"]);
        map.insert('s', vec!["sa", "sai", "san", "sang", "sao", "se", "sen", "seng", "si", "song", "sou", "su", "suan", "sui", "sun", "suo"]);
        map.insert('t', vec!["ta", "tai", "tan", "tang", "tao", "te", "teng", "ti", "tian", "tiao", "tie", "ting", "tong", "tou", "tu", "tuan", "tui", "tun", "tuo"]);
        map.insert('w', vec!["wa", "wai", "wan", "wang", "wei", "wen", "weng", "wo", "wu"]);
        map.insert('x', vec!["xi", "xia", "xian", "xiang", "xiao", "xie", "xin", "xing", "xiong", "xiu", "xu", "xuan", "xue", "xun"]);
        map.insert('y', vec!["ya", "yan", "yang", "yao", "ye", "yi", "yin", "ying", "yo", "yong", "you", "yu", "yuan", "yue", "yun"]);
        map.insert('z', vec!["za", "zai", "zan", "zang", "zao", "ze", "zei", "zen", "zeng", "zi", "zong", "zou", "zu", "zuan", "zui", "zun", "zuo"]);
        map.insert('c', vec!["cha", "chai", "chan", "chang", "chao", "che", "chen", "cheng", "chi", "chong", "chou", "chu", "chuai", "chuan", "chuang", "chui", "chun", "chuo"]);
        map.insert('s', vec!["sha", "shai", "shan", "shang", "shao", "she", "shen", "sheng", "shi", "shou", "shu", "shua", "shuai", "shuan", "shuang", "shui", "shun", "shuo"]);
        map.insert('z', vec!["zha", "zhai", "zhan", "zhang", "zhao", "zhe", "zhen", "zheng", "zhi", "zhong", "zhou", "zhu", "zhua", "zhuai", "zhuan", "zhuang", "zhui", "zhun", "zhuo"]);
        map
    };
}

impl SystemDict {
    pub fn new() -> Self {
        let start_time = Instant::now();
        info!("SystemDict::new() - Starting dictionary initialization");
        
        let mut dict = SystemDict {
            fst_map: None,
            word_data: HashMap::new(),
            pinyin_to_words: HashMap::new(),
            initial_map: HashMap::new(),
            mmap_dict: Arc::new(RwLock::new(MemoryMappedDict::new())),
            fst_dict: None,
            word_map: None,
            lazy_loaded: false,
        };
        
        dict.load_builtin_dictionary();
        dict.try_load_fst_dict();
        dict.try_load_mmap_dict();
        dict.lazy_loaded = true;
        
        let elapsed = start_time.elapsed();
        info!("SystemDict::new() - Initialization completed in {:?}", elapsed);
        debug!("SystemDict::new() - word_data size: {}, pinyin_to_words size: {}", 
               dict.word_data.len(), dict.pinyin_to_words.len());
        
        dict
    }
    
    fn try_load_fst_dict(&mut self) {
        let start_time = Instant::now();
        info!("SystemDict::try_load_fst_dict() - Searching for FST dictionary");
        
        let possible_asset_paths = [
            "./assets",
            "/usr/share/smart_pinyin/assets",
            "/etc/smart_pinyin/assets",
        ];
        
        for asset_dir in possible_asset_paths {
            let fst_path = Path::new(asset_dir).join("pinyin_dict.fst");
            let map_path = Path::new(asset_dir).join("pinyin_word_map.bin");
            
            if fst_path.exists() && map_path.exists() {
                info!("SystemDict::try_load_fst_dict() - Found FST files in: {}", asset_dir);
                
                // 加载 FST 词典
                match FstDict::load(fst_path.to_str().unwrap(), None) {
                    Ok(fst) => {
                        self.fst_dict = Some(Arc::new(RwLock::new(fst)));
                        info!("SystemDict::try_load_fst_dict() - FST dictionary loaded: {} entries", 
                              self.fst_dict.as_ref().unwrap().read().unwrap().len());
                    }
                    Err(e) => {
                        warn!("SystemDict::try_load_fst_dict() - Failed to load FST dict: {}", e);
                        continue;
                    }
                }
                
                // 加载词映射
                match BinaryWordMap::load(map_path.to_str().unwrap()) {
                    Ok(map) => {
                        self.word_map = Some(Arc::new(RwLock::new(map)));
                        info!("SystemDict::try_load_fst_dict() - Word map loaded: {} pinyin entries", 
                              self.word_map.as_ref().unwrap().read().unwrap().len());
                    }
                    Err(e) => {
                        warn!("SystemDict::try_load_fst_dict() - Failed to load word map: {}", e);
                        continue;
                    }
                }
                
                let elapsed = start_time.elapsed();
                info!("SystemDict::try_load_fst_dict() - FST dictionary loaded in {:?}", elapsed);
                return;
            } else {
                debug!("SystemDict::try_load_fst_dict() - FST files not found in: {}", asset_dir);
            }
        }
        
        let elapsed = start_time.elapsed();
        info!("SystemDict::try_load_fst_dict() - No FST dictionary loaded (searched in {:?})", elapsed);
    }
    
    fn try_load_mmap_dict(&mut self) {
        let start_time = Instant::now();
        info!("SystemDict::try_load_mmap_dict() - Searching for memory-mapped dictionary");
        
        let possible_paths = [
            "./data/dict.spyd",
            "/usr/share/smart_pinyin/dict.spyd",
            "/etc/smart_pinyin/dict.spyd",
        ];
        
        for path in possible_paths {
            if Path::new(path).exists() {
                info!("SystemDict::try_load_mmap_dict() - Found dict file: {}", path);
                
                let lock_start = Instant::now();
                let mut mmap_dict = self.mmap_dict.write().unwrap();
                let lock_elapsed = lock_start.elapsed();
                debug!("SystemDict::try_load_mmap_dict() - Acquired write lock in {:?}", lock_elapsed);
                
                match mmap_dict.load(path) {
                    Ok(_) => {
                        let elapsed = start_time.elapsed();
                        info!("SystemDict::try_load_mmap_dict() - Successfully loaded from {} in {:?}", 
                              path, elapsed);
                        return;
                    }
                    Err(e) => {
                        warn!("SystemDict::try_load_mmap_dict() - Failed to load mmap dict from {}: {}", 
                              path, e);
                    }
                }
            } else {
                debug!("SystemDict::try_load_mmap_dict() - Dict file not found: {}", path);
            }
        }
        
        let elapsed = start_time.elapsed();
        info!("SystemDict::try_load_mmap_dict() - No memory-mapped dictionary loaded (searched in {:?})", 
              elapsed);
    }
    
    fn load_builtin_dictionary(&mut self) {
        let words = [
            ("我", "wo", 1000), ("你", "ni", 900), ("他", "ta", 800), ("她", "ta", 750),
            ("它", "ta", 700), ("这", "zhe", 650), ("那", "na", 600), ("什么", "shen me", 550),
            ("怎么", "zen me", 500), ("为什么", "wei shen me", 450), ("因为", "yin wei", 400),
            ("所以", "suo yi", 380), ("但是", "dan shi", 360), ("如果", "ru guo", 340),
            ("今天", "jin tian", 320), ("明天", "ming tian", 300), ("昨天", "zuo tian", 280),
            ("天气", "tian qi", 260), ("时间", "shi jian", 240), ("工作", "gong zuo", 220),
            ("学习", "xue xi", 200), ("生活", "sheng huo", 180), ("朋友", "peng you", 160),
            ("微信", "wei xin", 150), ("聊天", "liao tian", 140), ("消息", "xiao xi", 130),
            ("视频", "shi pin", 120), ("语音", "yu yin", 110), ("图片", "tu pian", 100),
            ("文件", "wen jian", 90), ("红包", "hong bao", 80), ("转账", "zhuan zhang", 70),
            ("支付", "zhi fu", 60), ("手机", "shou ji", 50), ("电脑", "dian nao", 45),
            ("网络", "wang luo", 40), ("软件", "ruan jian", 35), ("系统", "xi tong", 30),
            ("应用", "ying yong", 25), ("功能", "gong neng", 20), ("设置", "she zhi", 15),
            ("帮助", "bang zhu", 10), ("问题", "wen ti", 8), ("解决", "jie jue", 6),
            ("方法", "fang fa", 5), ("重要", "zhong yao", 4), ("需要", "xu yao", 3),
            ("可以", "ke yi", 2), ("应该", "ying gai", 1),
            ("西安", "xi an", 500), ("先", "xian", 400), ("县", "xian", 300), ("现", "xian", 200),
            ("线", "xian", 150), ("限", "xian", 100), ("显", "xian", 80), ("鲜", "xian", 60),
            ("金", "jin", 350), ("近", "jin", 300), ("进", "jin", 250), ("今", "jin", 200),
            ("斤", "jin", 150), ("尽", "jin", 100), ("紧", "jin", 80), ("锦", "jin", 50),
            ("北京", "bei jing", 600), ("背景", "bei jing", 300), ("北边", "bei bian", 200),
            ("被", "bei", 150), ("备", "bei", 100), ("杯", "bei", 80), ("辈", "bei", 50),
            ("上海", "shang hai", 550), ("伤害", "shang hai", 200), ("商行", "shang hang", 150),
            ("上山", "shang shan", 100), ("尚", "shang", 80), ("赏", "shang", 50),
            ("深圳", "shen zhen", 400), ("生病", "sheng bing", 250), ("身体", "shen ti", 200),
            ("申请", "shen qing", 150), ("审查", "shen cha", 100), ("神", "shen", 80),
            ("知道", "zhi dao", 450), ("指导", "zhi dao", 200), ("制造", "zhi zao", 150),
            ("治理", "zhi li", 100), ("质量", "zhi liang", 80), ("至于", "zhi yu", 60),
            ("中国", "zhong guo", 700), ("中间", "zhong jian", 300), ("重要", "zhong yao", 250),
            ("中心", "zhong xin", 200), ("中学", "zhong xue", 150), ("种类", "zhong lei", 100),
        ];
        
        for (text, pinyin_str, freq) in words {
            let entry = WordEntry {
                text: text.to_string(),
                frequency: freq,
            };
            self.word_data.insert(text.to_string(), entry);
            
            let pinyins: Vec<String> = pinyin_str.split(' ').map(|s| s.to_string()).collect();
            self.pinyin_to_words
                .entry(pinyin_str.to_string())
                .or_insert_with(Vec::new)
                .push(text.to_string());
        }
    }
    
    fn load_corpus_from_file(&mut self) {
        let possible_paths = [
            "./data/sample_corpus.txt",
            "/usr/share/smart_pinyin/corpus.txt",
            "/etc/smart_pinyin/corpus.txt",
        ];
        
        for path in possible_paths {
            if Path::new(path).exists() {
                match fs::read_to_string(path) {
                    Ok(content) => {
                        self.parse_corpus_content(&content);
                        break;
                    }
                    Err(e) => {
                        eprintln!("Failed to load corpus from {}: {}", path, e);
                    }
                }
            }
        }
    }
    
    fn parse_corpus_content(&mut self, content: &str) {
        for line in content.lines() {
            let line = line.trim();
            
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 3 {
                let word = parts[0].trim();
                let pinyin = parts[1].trim().to_lowercase();
                let freq: u32 = match parts[2].trim().parse() {
                    Ok(f) => f,
                    Err(_) => 1,
                };
                
                let existing_entry = self.word_data.get(word);
                let new_freq = existing_entry.map(|e| e.frequency + freq).unwrap_or(freq);
                
                let entry = WordEntry {
                    text: word.to_string(),
                    frequency: new_freq,
                };
                
                self.word_data.insert(word.to_string(), entry);
                
                let pinyin_str = pinyin.replace(" ", "").replace("'", " ");
                self.pinyin_to_words
                    .entry(pinyin_str)
                    .or_insert_with(Vec::new)
                    .push(word.to_string());
            }
        }
    }
    
    fn build_fst_index(&mut self) {
        let mut builder = MapBuilder::memory();
        for (word, entry) in &self.word_data {
            let key = format!("{}:{}", entry.text, entry.frequency);
            builder.insert(key, entry.frequency as u64).unwrap();
        }
        self.fst_map = builder.into_map().unwrap();
    }
    
    pub fn lookup(&self, pinyin_segment: &str) -> Vec<WordEntry> {
        let start_time = Instant::now();
        debug!("SystemDict::lookup() - Starting lookup for '{}'", pinyin_segment);
        
        let mut results = Vec::new();
        
        let cache_start = Instant::now();
        if let Some(words) = self.pinyin_to_words.get(pinyin_segment) {
            for word in words {
                if let Some(entry) = self.word_data.get(word) {
                    results.push(entry.clone());
                }
            }
            debug!("SystemDict::lookup() - Cache lookup completed in {:?} - {} results", 
                   cache_start.elapsed(), results.len());
        } else {
            debug!("SystemDict::lookup() - No cache entry for '{}'", pinyin_segment);
        }
        
        // FST 词典查询（优先使用）
        let fst_start = Instant::now();
        let fst_count = self.lookup_fst(pinyin_segment, &mut results);
        let fst_elapsed = fst_start.elapsed();
        debug!("SystemDict::lookup() - FST lookup completed in {:?} - {} new results", 
               fst_elapsed, fst_count);
        
        let mmap_start = Instant::now();
        let mmap_result = self.lookup_mmap(pinyin_segment);
        let mmap_elapsed = mmap_start.elapsed();
        let mmap_count = mmap_result.len();
        
        for word in mmap_result {
            if !results.iter().any(|e| e.text == word) {
                results.push(WordEntry {
                    text: word,
                    frequency: 500,
                });
            }
        }
        debug!("SystemDict::lookup() - Mmap lookup completed in {:?} - {} new results", 
               mmap_elapsed, mmap_count);
        
        let fuzzy_start = Instant::now();
        let matched = self.lookup_by_fuzzy(pinyin_segment);
        let fuzzy_elapsed = fuzzy_start.elapsed();
        
        for word in matched {
            if let Some(entry) = self.word_data.get(&word) {
                if !results.iter().any(|e| e.text == entry.text) {
                    results.push(entry.clone());
                }
            }
        }
        debug!("SystemDict::lookup() - Fuzzy lookup completed in {:?} - {} new results", 
               fuzzy_elapsed, matched.len());
        
        let sort_start = Instant::now();
        results.sort_by(|a, b| b.frequency.cmp(&a.frequency));
        let sort_elapsed = sort_start.elapsed();
        debug!("SystemDict::lookup() - Sort completed in {:?}", sort_elapsed);
        
        if results.is_empty() {
            let demand_start = Instant::now();
            results = self.lookup_on_demand(pinyin_segment);
            debug!("SystemDict::lookup() - On-demand lookup completed in {:?} - {} results", 
                   demand_start.elapsed(), results.len());
        }
        
        let final_count = results.len();
        results.truncate(20);
        
        let total_elapsed = start_time.elapsed();
        debug!("SystemDict::lookup() - Completed in {:?} - {} final results (truncated from {})", 
               total_elapsed, results.len(), final_count);
        
        results
    }
    
    fn lookup_fst(&self, pinyin_segment: &str, results: &mut Vec<WordEntry>) -> usize {
        let mut added = 0;
        
        if let Some(ref word_map) = self.word_map {
            let map = word_map.read().unwrap();
            let word_entries = map.lookup(pinyin_segment);
            
            for (word, weight) in word_entries {
                if !results.iter().any(|e| e.text == word) {
                    results.push(WordEntry {
                        text: word,
                        frequency: weight,
                    });
                    added += 1;
                }
            }
        }
        
        added
    }
    
    fn lookup_by_fuzzy(&self, input: &str) -> Vec<String> {
        let mut results = HashSet::new();
        let initials: Vec<char> = input.chars().collect();
        
        if initials.is_empty() {
            return Vec::new();
        }
        
        let mut combinations = vec![vec![]];
        for &initial in &initials {
            let mut new_combinations = Vec::new();
            let pinyins = INITIAL_MAP.get(&initial).unwrap_or(&vec![]);
            
            for combo in &combinations {
                for &pinyin in pinyins {
                    let mut new_combo = combo.clone();
                    new_combo.push(pinyin);
                    new_combinations.push(new_combo);
                }
            }
            combinations = new_combinations;
        }
        
        for combo in combinations {
            let pinyin_str = combo.join(" ");
            if let Some(words) = self.pinyin_to_words.get(&pinyin_str) {
                results.extend(words.iter().cloned());
            }
        }
        
        results.into_iter().collect()
    }
    
    fn lookup_mmap(&self, pinyin_segment: &str) -> Vec<String> {
        let lock_start = Instant::now();
        let mmap_dict = self.mmap_dict.read().unwrap();
        let lock_elapsed = lock_start.elapsed();
        
        if lock_elapsed > std::time::Duration::from_millis(10) {
            warn!("SystemDict::lookup_mmap() - Long read lock acquisition: {:?}", lock_elapsed);
        } else {
            debug!("SystemDict::lookup_mmap() - Acquired read lock in {:?}", lock_elapsed);
        }
        
        let result = mmap_dict.lookup(pinyin_segment);
        debug!("SystemDict::lookup_mmap() - Lookup for '{}' returned {} results", 
               pinyin_segment, result.len());
        
        result
    }
    
    fn lookup_on_demand(&self, pinyin_segment: &str) -> Vec<WordEntry> {
        let start_time = Instant::now();
        info!("SystemDict::lookup_on_demand() - Falling back to on-demand file lookup for '{}'", 
              pinyin_segment);
        
        let mut results = Vec::new();
        let possible_paths = [
            "./data/dynamic_words.txt",
            "/usr/share/smart_pinyin/dynamic_words.txt",
        ];
        
        for path in possible_paths {
            if Path::new(path).exists() {
                info!("SystemDict::lookup_on_demand() - Reading dynamic words from: {}", path);
                
                let read_start = Instant::now();
                match fs::read_to_string(path) {
                    Ok(content) => {
                        let read_elapsed = read_start.elapsed();
                        debug!("SystemDict::lookup_on_demand() - File read completed in {:?}", read_elapsed);
                        
                        for line in content.lines() {
                            let line = line.trim();
                            if line.is_empty() || line.starts_with('#') {
                                continue;
                            }
                            
                            let parts: Vec<&str> = line.split('\t').collect();
                            if parts.len() >= 2 {
                                let word = parts[0].trim();
                                let pinyin = parts[1].trim().to_lowercase();
                                
                                if pinyin.contains(pinyin_segment) || pinyin_segment.contains(&pinyin) {
                                    let freq: u32 = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(100);
                                    results.push(WordEntry {
                                        text: word.to_string(),
                                        frequency: freq,
                                    });
                                }
                            }
                        }
                        
                        debug!("SystemDict::lookup_on_demand() - Parsed {} entries from file", results.len());
                    }
                    Err(e) => {
                        warn!("SystemDict::lookup_on_demand() - Failed to read {}: {}", path, e);
                    }
                }
                break;
            } else {
                debug!("SystemDict::lookup_on_demand() - Dynamic words file not found: {}", path);
            }
        }
        
        let elapsed = start_time.elapsed();
        info!("SystemDict::lookup_on_demand() - Completed in {:?} - {} results", elapsed, results.len());
        
        results
    }
    
    pub fn get_word_frequency(&self, word: &str) -> u32 {
        self.word_data.get(word).map(|e| e.frequency).unwrap_or(1)
    }
    
    pub fn contains_word(&self, word: &str) -> bool {
        self.word_data.contains_key(word)
    }
}