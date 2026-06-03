use std::collections::{HashMap, HashSet};

use crate::dictionary::SystemDict;
use crate::user_db::UserDb;
use crate::viterbi::{Decoder, DagNode};

#[derive(Debug, Clone)]
pub struct InputContext {
    pub raw_input: String,
    pub cursor_pos: usize,
    pub candidates: Vec<String>,
    pub preedit_text: String,
    pub is_composing: bool,
}

impl InputContext {
    pub fn new() -> Self {
        InputContext {
            raw_input: String::new(),
            cursor_pos: 0,
            candidates: Vec::new(),
            preedit_text: String::new(),
            is_composing: false,
        }
    }
}

pub struct PinyinEngine {
    dict: SystemDict,
    user_db: UserDb,
    decoder: Decoder,
    pinyin_map: HashMap<String, Vec<String>>,
    special_syllables: HashSet<String>,
}

impl PinyinEngine {
    pub fn new() -> Self {
        let mut engine = PinyinEngine {
            dict: SystemDict::new(),
            user_db: UserDb::new().unwrap_or_else(|_| {
                UserDb::new().unwrap()
            }),
            decoder: Decoder::new(),
            pinyin_map: HashMap::new(),
            special_syllables: HashSet::new(),
        };
        
        engine.init_pinyin_map();
        engine.init_special_syllables();
        engine.init_decoder_with_bigrams();
        
        engine
    }
    
    fn init_pinyin_map(&mut self) {
        let pinyin_list = [
            ("a", vec!["a"]), ("ai", vec!["ai"]), ("an", vec!["an"]), ("ang", vec!["ang"]), ("ao", vec!["ao"]),
            ("ba", vec!["ba"]), ("bai", vec!["bai"]), ("ban", vec!["ban"]), ("bang", vec!["bang"]), ("bao", vec!["bao"]),
            ("bei", vec!["bei"]), ("ben", vec!["ben"]), ("beng", vec!["beng"]), ("bi", vec!["bi"]), ("bian", vec!["bian"]),
            ("biao", vec!["biao"]), ("bie", vec!["bie"]), ("bin", vec!["bin"]), ("bing", vec!["bing"]), ("bo", vec!["bo"]),
            ("bu", vec!["bu"]), ("ca", vec!["ca"]), ("cai", vec!["cai"]), ("can", vec!["can"]), ("cang", vec!["cang"]),
            ("cao", vec!["cao"]), ("ce", vec!["ce"]), ("ceng", vec!["ceng"]), ("cha", vec!["cha"]), ("chai", vec!["chai"]),
            ("chan", vec!["chan"]), ("chang", vec!["chang"]), ("chao", vec!["chao"]), ("che", vec!["che"]), ("chen", vec!["chen"]),
            ("cheng", vec!["cheng"]), ("chi", vec!["chi"]), ("chong", vec!["chong"]), ("chou", vec!["chou"]), ("chu", vec!["chu"]),
            ("chuai", vec!["chuai"]), ("chuan", vec!["chuan"]), ("chuang", vec!["chuang"]), ("chui", vec!["chui"]), ("chun", vec!["chun"]),
            ("chuo", vec!["chuo"]), ("ci", vec!["ci"]), ("cong", vec!["cong"]), ("cou", vec!["cou"]), ("cu", vec!["cu"]),
            ("cuan", vec!["cuan"]), ("cui", vec!["cui"]), ("cun", vec!["cun"]), ("cuo", vec!["cuo"]), ("da", vec!["da"]),
            ("dai", vec!["dai"]), ("dan", vec!["dan"]), ("dang", vec!["dang"]), ("dao", vec!["dao"]), ("de", vec!["de"]),
            ("deng", vec!["deng"]), ("di", vec!["di"]), ("dian", vec!["dian"]), ("diao", vec!["diao"]), ("die", vec!["die"]),
            ("ding", vec!["ding"]), ("diu", vec!["diu"]), ("dong", vec!["dong"]), ("dou", vec!["dou"]), ("du", vec!["du"]),
            ("duan", vec!["duan"]), ("dui", vec!["dui"]), ("dun", vec!["dun"]), ("duo", vec!["duo"]), ("e", vec!["e"]),
            ("ei", vec!["ei"]), ("en", vec!["en"]), ("eng", vec!["eng"]), ("er", vec!["er"]), ("fa", vec!["fa"]),
            ("fan", vec!["fan"]), ("fang", vec!["fang"]), ("fei", vec!["fei"]), ("fen", vec!["fen"]), ("feng", vec!["feng"]),
            ("fo", vec!["fo"]), ("fou", vec!["fou"]), ("fu", vec!["fu"]), ("ga", vec!["ga"]), ("gai", vec!["gai"]),
            ("gan", vec!["gan"]), ("gang", vec!["gang"]), ("gao", vec!["gao"]), ("ge", vec!["ge"]), ("gei", vec!["gei"]),
            ("gen", vec!["gen"]), ("geng", vec!["geng"]), ("gong", vec!["gong"]), ("gou", vec!["gou"]), ("gu", vec!["gu"]),
            ("gua", vec!["gua"]), ("guai", vec!["guai"]), ("guan", vec!["guan"]), ("guang", vec!["guang"]), ("gui", vec!["gui"]),
            ("gun", vec!["gun"]), ("guo", vec!["guo"]), ("ha", vec!["ha"]), ("hai", vec!["hai"]), ("han", vec!["han"]),
            ("hang", vec!["hang"]), ("hao", vec!["hao"]), ("he", vec!["he"]), ("hei", vec!["hei"]), ("hen", vec!["hen"]),
            ("heng", vec!["heng"]), ("hong", vec!["hong"]), ("hou", vec!["hou"]), ("hu", vec!["hu"]), ("hua", vec!["hua"]),
            ("huai", vec!["huai"]), ("huan", vec!["huan"]), ("huang", vec!["huang"]), ("hui", vec!["hui"]), ("hun", vec!["hun"]),
            ("huo", vec!["huo"]), ("ji", vec!["ji"]), ("jia", vec!["jia"]), ("jian", vec!["jian"]), ("jiang", vec!["jiang"]),
            ("jiao", vec!["jiao"]), ("jie", vec!["jie"]), ("jin", vec!["jin"]), ("jing", vec!["jing"]), ("jiong", vec!["jiong"]),
            ("jiu", vec!["jiu"]), ("ju", vec!["ju"]), ("juan", vec!["juan"]), ("jue", vec!["jue"]), ("jun", vec!["jun"]),
            ("ka", vec!["ka"]), ("kai", vec!["kai"]), ("kan", vec!["kan"]), ("kang", vec!["kang"]), ("kao", vec!["kao"]),
            ("ke", vec!["ke"]), ("ken", vec!["ken"]), ("keng", vec!["keng"]), ("kong", vec!["kong"]), ("kou", vec!["kou"]),
            ("ku", vec!["ku"]), ("kua", vec!["kua"]), ("kuai", vec!["kuai"]), ("kuan", vec!["kuan"]), ("kuang", vec!["kuang"]),
            ("kui", vec!["kui"]), ("kun", vec!["kun"]), ("kuo", vec!["kuo"]), ("la", vec!["la"]), ("lai", vec!["lai"]),
            ("lan", vec!["lan"]), ("lang", vec!["lang"]), ("lao", vec!["lao"]), ("le", vec!["le"]), ("lei", vec!["lei"]),
            ("leng", vec!["leng"]), ("li", vec!["li"]), ("lia", vec!["lia"]), ("lian", vec!["lian"]), ("liang", vec!["liang"]),
            ("liao", vec!["liao"]), ("lie", vec!["lie"]), ("lin", vec!["lin"]), ("ling", vec!["ling"]), ("liu", vec!["liu"]),
            ("long", vec!["long"]), ("lou", vec!["lou"]), ("lu", vec!["lu"]), ("lv", vec!["lv"]), ("luan", vec!["luan"]),
            ("lue", vec!["lue"]), ("lun", vec!["lun"]), ("luo", vec!["luo"]), ("ma", vec!["ma"]), ("mai", vec!["mai"]),
            ("man", vec!["man"]), ("mang", vec!["mang"]), ("mao", vec!["mao"]), ("me", vec!["me"]), ("mei", vec!["mei"]),
            ("men", vec!["men"]), ("meng", vec!["meng"]), ("mi", vec!["mi"]), ("mian", vec!["mian"]), ("miao", vec!["miao"]),
            ("mie", vec!["mie"]), ("min", vec!["min"]), ("ming", vec!["ming"]), ("miu", vec!["miu"]), ("mo", vec!["mo"]),
            ("mou", vec!["mou"]), ("mu", vec!["mu"]), ("na", vec!["na"]), ("nai", vec!["nai"]), ("nan", vec!["nan"]),
            ("nang", vec!["nang"]), ("nao", vec!["nao"]), ("ne", vec!["ne"]), ("nei", vec!["nei"]), ("nen", vec!["nen"]),
            ("neng", vec!["neng"]), ("ni", vec!["ni"]), ("nian", vec!["nian"]), ("niang", vec!["niang"]), ("niao", vec!["niao"]),
            ("nie", vec!["nie"]), ("nin", vec!["nin"]), ("ning", vec!["ning"]), ("niu", vec!["niu"]), ("nong", vec!["nong"]),
            ("nu", vec!["nu"]), ("nv", vec!["nv"]), ("nuan", vec!["nuan"]), ("nue", vec!["nue"]), ("nuo", vec!["nuo"]),
            ("o", vec!["o"]), ("ou", vec!["ou"]), ("pa", vec!["pa"]), ("pai", vec!["pai"]), ("pan", vec!["pan"]),
            ("pang", vec!["pang"]), ("pao", vec!["pao"]), ("pei", vec!["pei"]), ("pen", vec!["pen"]), ("peng", vec!["peng"]),
            ("pi", vec!["pi"]), ("pian", vec!["pian"]), ("piao", vec!["piao"]), ("pie", vec!["pie"]), ("pin", vec!["pin"]),
            ("ping", vec!["ping"]), ("po", vec!["po"]), ("pou", vec!["pou"]), ("pu", vec!["pu"]), ("qi", vec!["qi"]),
            ("qia", vec!["qia"]), ("qian", vec!["qian"]), ("qiang", vec!["qiang"]), ("qiao", vec!["qiao"]), ("qie", vec!["qie"]),
            ("qin", vec!["qin"]), ("qing", vec!["qing"]), ("qiong", vec!["qiong"]), ("qiu", vec!["qiu"]), ("qu", vec!["qu"]),
            ("quan", vec!["quan"]), ("que", vec!["que"]), ("qun", vec!["qun"]), ("ran", vec!["ran"]), ("rang", vec!["rang"]),
            ("rao", vec!["rao"]), ("re", vec!["re"]), ("ren", vec!["ren"]), ("reng", vec!["reng"]), ("ri", vec!["ri"]),
            ("rong", vec!["rong"]), ("rou", vec!["rou"]), ("ru", vec!["ru"]), ("ruan", vec!["ruan"]), ("rui", vec!["rui"]),
            ("run", vec!["run"]), ("ruo", vec!["ruo"]), ("sa", vec!["sa"]), ("sai", vec!["sai"]), ("san", vec!["san"]),
            ("sang", vec!["sang"]), ("sao", vec!["sao"]), ("se", vec!["se"]), ("sen", vec!["sen"]), ("seng", vec!["seng"]),
            ("sha", vec!["sha"]), ("shai", vec!["shai"]), ("shan", vec!["shan"]), ("shang", vec!["shang"]), ("shao", vec!["shao"]),
            ("she", vec!["she"]), ("shen", vec!["shen"]), ("sheng", vec!["sheng"]), ("shi", vec!["shi"]), ("shou", vec!["shou"]),
            ("shu", vec!["shu"]), ("shua", vec!["shua"]), ("shuai", vec!["shuai"]), ("shuan", vec!["shuan"]), ("shuang", vec!["shuang"]),
            ("shui", vec!["shui"]), ("shun", vec!["shun"]), ("shuo", vec!["shuo"]), ("si", vec!["si"]), ("song", vec!["song"]),
            ("sou", vec!["sou"]), ("su", vec!["su"]), ("suan", vec!["suan"]), ("sui", vec!["sui"]), ("sun", vec!["sun"]),
            ("suo", vec!["suo"]), ("ta", vec!["ta"]), ("tai", vec!["tai"]), ("tan", vec!["tan"]), ("tang", vec!["tang"]),
            ("tao", vec!["tao"]), ("te", vec!["te"]), ("teng", vec!["teng"]), ("ti", vec!["ti"]), ("tian", vec!["tian"]),
            ("tiao", vec!["tiao"]), ("tie", vec!["tie"]), ("ting", vec!["ting"]), ("tong", vec!["tong"]), ("tou", vec!["tou"]),
            ("tu", vec!["tu"]), ("tuan", vec!["tuan"]), ("tui", vec!["tui"]), ("tun", vec!["tun"]), ("tuo", vec!["tuo"]),
            ("wa", vec!["wa"]), ("wai", vec!["wai"]), ("wan", vec!["wan"]), ("wang", vec!["wang"]), ("wei", vec!["wei"]),
            ("wen", vec!["wen"]), ("weng", vec!["weng"]), ("wo", vec!["wo"]), ("wu", vec!["wu"]), ("xi", vec!["xi"]),
            ("xia", vec!["xia"]), ("xian", vec!["xian"]), ("xiang", vec!["xiang"]), ("xiao", vec!["xiao"]), ("xie", vec!["xie"]),
            ("xin", vec!["xin"]), ("xing", vec!["xing"]), ("xiong", vec!["xiong"]), ("xiu", vec!["xiu"]), ("xu", vec!["xu"]),
            ("xuan", vec!["xuan"]), ("xue", vec!["xue"]), ("xun", vec!["xun"]), ("ya", vec!["ya"]), ("yan", vec!["yan"]),
            ("yang", vec!["yang"]), ("yao", vec!["yao"]), ("ye", vec!["ye"]), ("yi", vec!["yi"]), ("yin", vec!["yin"]),
            ("ying", vec!["ying"]), ("yo", vec!["yo"]), ("yong", vec!["yong"]), ("you", vec!["you"]), ("yu", vec!["yu"]),
            ("yuan", vec!["yuan"]), ("yue", vec!["yue"]), ("yun", vec!["yun"]), ("za", vec!["za"]), ("zai", vec!["zai"]),
            ("zan", vec!["zan"]), ("zang", vec!["zang"]), ("zao", vec!["zao"]), ("ze", vec!["ze"]), ("zei", vec!["zei"]),
            ("zen", vec!["zen"]), ("zeng", vec!["zeng"]), ("zha", vec!["zha"]), ("zhai", vec!["zhai"]), ("zhan", vec!["zhan"]),
            ("zhang", vec!["zhang"]), ("zhao", vec!["zhao"]), ("zhe", vec!["zhe"]), ("zhen", vec!["zhen"]), ("zheng", vec!["zheng"]),
            ("zhi", vec!["zhi"]), ("zhong", vec!["zhong"]), ("zhou", vec!["zhou"]), ("zhu", vec!["zhu"]), ("zhua", vec!["zhua"]),
            ("zhuai", vec!["zhuai"]), ("zhuan", vec!["zhuan"]), ("zhuang", vec!["zhuang"]), ("zhui", vec!["zhui"]), ("zhun", vec!["zhun"]),
            ("zhuo", vec!["zhuo"]), ("zi", vec!["zi"]), ("zong", vec!["zong"]), ("zou", vec!["zou"]), ("zu", vec!["zu"]),
            ("zuan", vec!["zuan"]), ("zui", vec!["zui"]), ("zun", vec!["zun"]), ("zuo", vec!["zuo"]),
        ];
        
        for (pinyin, _) in pinyin_list {
            self.pinyin_map.insert(pinyin.to_string(), vec![pinyin.to_string()]);
        }
    }
    
    fn init_special_syllables(&mut self) {
        let special = ["xi", "xian", "jiang", "jing", "cheng", "sheng", "fang", "feng"];
        for s in special {
            self.special_syllables.insert(s.to_string());
        }
    }
    
    fn init_decoder_with_bigrams(&mut self) {
        let common_bigrams = [
            ["我", "们"], ["你", "好"], ["他", "们"], ["这", "是"], ["那", "是"],
            ["今", "天"], ["明", "天"], ["昨", "天"], ["天", "气"], ["时", "间"],
            ["工", "作"], ["学", "习"], ["生", "活"], ["朋", "友"], ["微", "信"],
            ["聊", "天"], ["消", "息"], ["视", "频"], ["语", "音"], ["图", "片"],
            ["文", "件"], ["红", "包"], ["转", "账"], ["支", "付"], ["手", "机"],
            ["电", "脑"], ["网", "络"], ["软", "件"], ["系", "统"], ["应", "用"],
            ["功", "能"], ["设", "置"], ["帮", "助"], ["问", "题"], ["解", "决"],
            ["方", "法"], ["重", "要"], ["需", "要"], ["可", "以"], ["应", "该"],
            ["中", "国"], ["北", "京"], ["上", "海"], ["深", "圳"], ["西", "安"],
            ["知", "道"], ["指", "导"], ["制", "造"], ["治", "理"], ["质", "量"],
            ["什", "么"], ["怎", "么"], ["为", "什", "么"], ["因", "为"], ["所", "以"],
            ["但", "是"], ["如", "果"], ["虽", "然"], ["而", "且"], ["或", "者"],
        ];
        
        for bigram in common_bigrams {
            self.decoder.train_bigram(bigram);
        }
    }
    
    pub fn on_keystroke(&mut self, ctx: &mut InputContext, ch: char) {
        if !ch.is_ascii_lowercase() && !ch.is_ascii_uppercase() {
            return;
        }
        
        ctx.raw_input.push(ch.to_ascii_lowercase());
        ctx.is_composing = true;
        
        let pinyin_segments = self.parse_pinyin(&ctx.raw_input);
        ctx.preedit_text = pinyin_segments.join(" ");
        
        self.generate_candidates(ctx, &pinyin_segments);
    }
    
    pub fn on_backspace(&mut self, ctx: &mut InputContext) {
        if !ctx.raw_input.is_empty() {
            ctx.raw_input.pop();
            
            if ctx.raw_input.is_empty() {
                ctx.is_composing = false;
                ctx.candidates.clear();
                ctx.preedit_text.clear();
            } else {
                let pinyin_segments = self.parse_pinyin(&ctx.raw_input);
                ctx.preedit_text = pinyin_segments.join(" ");
                self.generate_candidates(ctx, &pinyin_segments);
            }
        }
    }
    
    pub fn on_select_candidate(&mut self, ctx: &mut InputContext, index: usize) {
        if index < ctx.candidates.len() {
            let selected = &ctx.candidates[index];
            let _ = self.user_db.record_selection(selected, &ctx.raw_input);
            
            if let Some(pinyin_str) = self.get_pinyin_for_word(selected) {
                let _ = self.user_db.record_selection(selected, pinyin_str);
            }
            
            let prev_word = ctx.candidates.get(index.wrapping_sub(1));
            if let Some(prev) = prev_word {
                let _ = self.user_db.record_bigram(prev, selected);
            }
            
            ctx.raw_input.clear();
            ctx.candidates.clear();
            ctx.preedit_text.clear();
            ctx.is_composing = false;
        }
    }
    
    pub fn reset_context(&mut self, ctx: &mut InputContext) {
        ctx.raw_input.clear();
        ctx.candidates.clear();
        ctx.preedit_text.clear();
        ctx.cursor_pos = 0;
        ctx.is_composing = false;
    }
    
    pub fn get_candidates(&self, ctx: &InputContext) -> Vec<String> {
        ctx.candidates.clone()
    }
    
    pub fn get_preedit(&self, ctx: &InputContext) -> String {
        ctx.preedit_text.clone()
    }
    
    fn parse_pinyin(&self, input: &str) -> Vec<String> {
        let mut result = Vec::new();
        let mut start = 0;
        let input_chars: Vec<char> = input.chars().collect();
        let n = input_chars.len();
        
        while start < n {
            let mut found = false;
            
            for len in (1..=3).rev() {
                if start + len <= n {
                    let substring: String = input_chars[start..start+len].iter().collect();
                    
                    if self.pinyin_map.contains_key(&substring) {
                        if self.needs_separator(&result, &substring, start, n, &input_chars) {
                            if !result.is_empty() {
                                let last = result.pop().unwrap();
                                if last.len() >= 2 {
                                    let new_last: String = last.chars().take(last.len() - 1).collect();
                                    result.push(new_last);
                                    result.push(last.chars().last().unwrap().to_string());
                                }
                            }
                            result.push("a".to_string());
                        }
                        
                        result.push(substring);
                        start += len;
                        found = true;
                        break;
                    }
                }
            }
            
            if !found {
                start += 1;
            }
        }
        
        result
    }
    
    fn needs_separator(&self, result: &[String], current: &str, pos: usize, total: usize, chars: &[char]) -> bool {
        if result.is_empty() || pos == 0 {
            return false;
        }
        
        let last_char = chars[pos - 1];
        let last_pinyin = result.last().unwrap();
        
        if current == "an" && (last_pinyin == "xi" || last_pinyin == "qi") {
            let remaining: String = chars[pos..total].iter().collect();
            if !remaining.starts_with("g") && !remaining.starts_with("n") {
                return true;
            }
        }
        
        if last_char == 'x' && current.starts_with('i') {
            return true;
        }
        
        false
    }
    
    fn generate_candidates(&mut self, ctx: &mut InputContext, pinyin_segments: &[String]) {
        if pinyin_segments.is_empty() {
            ctx.candidates.clear();
            return;
        }
        
        let graph = self.decoder.build_dag(pinyin_segments, &self.dict);
        
        if graph.is_empty() {
            ctx.candidates = self.get_fallback_candidates(pinyin_segments);
            return;
        }
        
        let decoded = self.decoder.decode(&ctx.raw_input, graph);
        
        if !decoded.is_empty() {
            ctx.candidates = vec![decoded.join("")];
            
            let mut single_word_candidates = Vec::new();
            for segment in pinyin_segments {
                let entries = self.dict.lookup(segment);
                for entry in entries {
                    single_word_candidates.push(entry.text);
                }
            }
            
            ctx.candidates.extend(single_word_candidates);
            ctx.candidates.dedup();
            ctx.candidates.truncate(9);
        } else {
            ctx.candidates = self.get_fallback_candidates(pinyin_segments);
        }
    }
    
    fn get_fallback_candidates(&self, pinyin_segments: &[String]) -> Vec<String> {
        let mut candidates = Vec::new();
        
        for segment in pinyin_segments {
            let entries = self.dict.lookup(segment);
            for entry in entries {
                candidates.push(entry.text);
            }
        }
        
        candidates.dedup();
        candidates.truncate(9);
        candidates
    }
    
    fn get_pinyin_for_word(&self, word: &str) -> Option<String> {
        for (pinyin, words) in &self.dict.pinyin_to_words {
            if words.contains(&word.to_string()) {
                return Some(pinyin.clone());
            }
        }
        None
    }
}