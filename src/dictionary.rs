use fst::{Map, MapBuilder};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct WordEntry {
    pub text: String,
    pub frequency: u32,
}

pub struct SystemDict {
    fst_map: Map<&'static [u8]>,
    word_data: HashMap<String, WordEntry>,
    pinyin_to_words: HashMap<String, Vec<String>>,
    initial_map: HashMap<char, Vec<String>>,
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
        let mut dict = SystemDict {
            fst_map: Map::new(),
            word_data: HashMap::new(),
            pinyin_to_words: HashMap::new(),
            initial_map: HashMap::new(),
        };
        
        dict.load_builtin_dictionary();
        dict.build_fst_index();
        dict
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
    
    fn build_fst_index(&mut self) {
        let mut builder = MapBuilder::memory();
        for (word, entry) in &self.word_data {
            let key = format!("{}:{}", entry.text, entry.frequency);
            builder.insert(key, entry.frequency as u64).unwrap();
        }
        self.fst_map = builder.into_map().unwrap();
    }
    
    pub fn lookup(&self, pinyin_segment: &str) -> Vec<WordEntry> {
        let mut results = Vec::new();
        
        if let Some(words) = self.pinyin_to_words.get(pinyin_segment) {
            for word in words {
                if let Some(entry) = self.word_data.get(word) {
                    results.push(entry.clone());
                }
            }
        }
        
        let matched = self.lookup_by_fuzzy(pinyin_segment);
        for word in matched {
            if let Some(entry) = self.word_data.get(&word) {
                if !results.iter().any(|e| e.text == entry.text) {
                    results.push(entry.clone());
                }
            }
        }
        
        results.sort_by(|a, b| b.frequency.cmp(&a.frequency));
        results.truncate(20);
        results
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
    
    pub fn get_word_frequency(&self, word: &str) -> u32 {
        self.word_data.get(word).map(|e| e.frequency).unwrap_or(1)
    }
    
    pub fn contains_word(&self, word: &str) -> bool {
        self.word_data.contains_key(word)
    }
}