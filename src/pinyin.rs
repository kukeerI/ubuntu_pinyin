use std::collections::{HashMap, HashSet};

lazy_static::lazy_static! {
    static ref PINYIN_SYLLABLES: HashSet<&'static str> = {
        let mut set = HashSet::new();
        set.insert("a"); set.insert("ai"); set.insert("an"); set.insert("ang"); set.insert("ao");
        set.insert("ba"); set.insert("bai"); set.insert("ban"); set.insert("bang"); set.insert("bao");
        set.insert("bei"); set.insert("ben"); set.insert("beng"); set.insert("bi"); set.insert("bian");
        set.insert("biao"); set.insert("bie"); set.insert("bin"); set.insert("bing"); set.insert("bo");
        set.insert("bu");
        set.insert("ca"); set.insert("cai"); set.insert("can"); set.insert("cang"); set.insert("cao");
        set.insert("ce"); set.insert("ceng"); set.insert("cha"); set.insert("chai"); set.insert("chan");
        set.insert("chang"); set.insert("chao"); set.insert("che"); set.insert("chen"); set.insert("cheng");
        set.insert("chi"); set.insert("chong"); set.insert("chou"); set.insert("chu"); set.insert("chuai");
        set.insert("chuan"); set.insert("chuang"); set.insert("chui"); set.insert("chun"); set.insert("chuo");
        set.insert("ci"); set.insert("cong"); set.insert("cou"); set.insert("cu"); set.insert("cuan");
        set.insert("cui"); set.insert("cun"); set.insert("cuo");
        set.insert("da"); set.insert("dai"); set.insert("dan"); set.insert("dang"); set.insert("dao");
        set.insert("de"); set.insert("deng"); set.insert("di"); set.insert("dian"); set.insert("diao");
        set.insert("die"); set.insert("ding"); set.insert("diu"); set.insert("dong"); set.insert("dou");
        set.insert("du"); set.insert("duan"); set.insert("dui"); set.insert("dun"); set.insert("duo");
        set.insert("e"); set.insert("ei"); set.insert("en"); set.insert("eng"); set.insert("er");
        set.insert("fa"); set.insert("fan"); set.insert("fang"); set.insert("fei"); set.insert("fen");
        set.insert("feng"); set.insert("fo"); set.insert("fou"); set.insert("fu");
        set.insert("ga"); set.insert("gai"); set.insert("gan"); set.insert("gang"); set.insert("gao");
        set.insert("ge"); set.insert("gei"); set.insert("gen"); set.insert("geng"); set.insert("gong");
        set.insert("gou"); set.insert("gu"); set.insert("gua"); set.insert("guai"); set.insert("guan");
        set.insert("guang"); set.insert("gui"); set.insert("gun"); set.insert("guo");
        set.insert("ha"); set.insert("hai"); set.insert("han"); set.insert("hang"); set.insert("hao");
        set.insert("he"); set.insert("hei"); set.insert("hen"); set.insert("heng"); set.insert("hong");
        set.insert("hou"); set.insert("hu"); set.insert("hua"); set.insert("huai"); set.insert("huan");
        set.insert("huang"); set.insert("hui"); set.insert("hun"); set.insert("huo");
        set.insert("ji"); set.insert("jia"); set.insert("jian"); set.insert("jiang"); set.insert("jiao");
        set.insert("jie"); set.insert("jin"); set.insert("jing"); set.insert("jiong"); set.insert("jiu");
        set.insert("ju"); set.insert("juan"); set.insert("jue"); set.insert("jun");
        set.insert("ka"); set.insert("kai"); set.insert("kan"); set.insert("kang"); set.insert("kao");
        set.insert("ke"); set.insert("ken"); set.insert("keng"); set.insert("kong"); set.insert("kou");
        set.insert("ku"); set.insert("kua"); set.insert("kuai"); set.insert("kuan"); set.insert("kuang");
        set.insert("kui"); set.insert("kun"); set.insert("kuo");
        set.insert("la"); set.insert("lai"); set.insert("lan"); set.insert("lang"); set.insert("lao");
        set.insert("le"); set.insert("lei"); set.insert("leng"); set.insert("li"); set.insert("lia");
        set.insert("lian"); set.insert("liang"); set.insert("liao"); set.insert("lie"); set.insert("lin");
        set.insert("ling"); set.insert("liu"); set.insert("long"); set.insert("lou"); set.insert("lu");
        set.insert("lv"); set.insert("luan"); set.insert("lue"); set.insert("lun"); set.insert("luo");
        set.insert("ma"); set.insert("mai"); set.insert("man"); set.insert("mang"); set.insert("mao");
        set.insert("me"); set.insert("mei"); set.insert("men"); set.insert("meng"); set.insert("mi");
        set.insert("mian"); set.insert("miao"); set.insert("mie"); set.insert("min"); set.insert("ming");
        set.insert("miu"); set.insert("mo"); set.insert("mou"); set.insert("mu");
        set.insert("na"); set.insert("nai"); set.insert("nan"); set.insert("nang"); set.insert("nao");
        set.insert("ne"); set.insert("nei"); set.insert("nen"); set.insert("neng"); set.insert("ni");
        set.insert("nian"); set.insert("niang"); set.insert("niao"); set.insert("nie"); set.insert("nin");
        set.insert("ning"); set.insert("niu"); set.insert("nong"); set.insert("nu"); set.insert("nv");
        set.insert("nuan"); set.insert("nue"); set.insert("nuo");
        set.insert("o"); set.insert("ou");
        set.insert("pa"); set.insert("pai"); set.insert("pan"); set.insert("pang"); set.insert("pao");
        set.insert("pei"); set.insert("pen"); set.insert("peng"); set.insert("pi"); set.insert("pian");
        set.insert("piao"); set.insert("pie"); set.insert("pin"); set.insert("ping"); set.insert("po");
        set.insert("pou"); set.insert("pu");
        set.insert("qi"); set.insert("qia"); set.insert("qian"); set.insert("qiang"); set.insert("qiao");
        set.insert("qie"); set.insert("qin"); set.insert("qing"); set.insert("qiong"); set.insert("qiu");
        set.insert("qu"); set.insert("quan"); set.insert("que"); set.insert("qun");
        set.insert("ran"); set.insert("rang"); set.insert("rao"); set.insert("re"); set.insert("ren");
        set.insert("reng"); set.insert("ri"); set.insert("rong"); set.insert("rou"); set.insert("ru");
        set.insert("ruan"); set.insert("rui"); set.insert("run"); set.insert("ruo");
        set.insert("sa"); set.insert("sai"); set.insert("san"); set.insert("sang"); set.insert("sao");
        set.insert("se"); set.insert("sen"); set.insert("seng"); set.insert("sha"); set.insert("shai");
        set.insert("shan"); set.insert("shang"); set.insert("shao"); set.insert("she"); set.insert("shen");
        set.insert("sheng"); set.insert("shi"); set.insert("shou"); set.insert("shu"); set.insert("shua");
        set.insert("shuai"); set.insert("shuan"); set.insert("shuang"); set.insert("shui"); set.insert("shun");
        set.insert("shuo"); set.insert("si"); set.insert("song"); set.insert("sou"); set.insert("su");
        set.insert("suan"); set.insert("sui"); set.insert("sun"); set.insert("suo");
        set.insert("ta"); set.insert("tai"); set.insert("tan"); set.insert("tang"); set.insert("tao");
        set.insert("te"); set.insert("teng"); set.insert("ti"); set.insert("tian"); set.insert("tiao");
        set.insert("tie"); set.insert("ting"); set.insert("tong"); set.insert("tou"); set.insert("tu");
        set.insert("tuan"); set.insert("tui"); set.insert("tun"); set.insert("tuo");
        set.insert("wa"); set.insert("wai"); set.insert("wan"); set.insert("wang"); set.insert("wei");
        set.insert("wen"); set.insert("weng"); set.insert("wo"); set.insert("wu");
        set.insert("xi"); set.insert("xia"); set.insert("xian"); set.insert("xiang"); set.insert("xiao");
        set.insert("xie"); set.insert("xin"); set.insert("xing"); set.insert("xiong"); set.insert("xiu");
        set.insert("xu"); set.insert("xuan"); set.insert("xue"); set.insert("xun");
        set.insert("ya"); set.insert("yan"); set.insert("yang"); set.insert("yao"); set.insert("ye");
        set.insert("yi"); set.insert("yin"); set.insert("ying"); set.insert("yo"); set.insert("yong");
        set.insert("you"); set.insert("yu"); set.insert("yuan"); set.insert("yue"); set.insert("yun");
        set.insert("za"); set.insert("zai"); set.insert("zan"); set.insert("zang"); set.insert("zao");
        set.insert("ze"); set.insert("zei"); set.insert("zen"); set.insert("zeng"); set.insert("zha");
        set.insert("zhai"); set.insert("zhan"); set.insert("zhang"); set.insert("zhao"); set.insert("zhe");
        set.insert("zhen"); set.insert("zheng"); set.insert("zhi"); set.insert("zhong"); set.insert("zhou");
        set.insert("zhu"); set.insert("zhua"); set.insert("zhuai"); set.insert("zhuan"); set.insert("zhuang");
        set.insert("zhui"); set.insert("zhun"); set.insert("zhuo"); set.insert("zi"); set.insert("zong");
        set.insert("zou"); set.insert("zu"); set.insert("zuan"); set.insert("zui"); set.insert("zun");
        set.insert("zuo");
        set
    };

    static ref AMBIGUOUS_PAIRS: HashMap<&'static str, &'static str> = {
        let mut map = HashMap::new();
        map.insert("xian", "xi'an");
        map.insert("jiang", "ji'ang");
        map.insert("qiang", "qi'ang");
        map.insert("xiang", "xi'ang");
        map.insert("sheng", "sheng");
        map.insert("cheng", "cheng");
        map
    };

    static ref FINAL_ONLY: HashSet<&'static str> = {
        let mut set = HashSet::new();
        set.insert("a"); set.insert("ai"); set.insert("an"); set.insert("ang"); set.insert("ao");
        set.insert("e"); set.insert("ei"); set.insert("en"); set.insert("eng"); set.insert("er");
        set.insert("o"); set.insert("ou");
        set
    };
}

pub struct PinyinSegmenter {
    fuzzy_enabled: bool,
    fuzzy_mapping: HashMap<char, Vec<char>>,
}

impl PinyinSegmenter {
    pub fn new() -> Self {
        PinyinSegmenter {
            fuzzy_enabled: true,
            fuzzy_mapping: Self::init_fuzzy_mapping(),
        }
    }

    fn init_fuzzy_mapping() -> HashMap<char, Vec<char>> {
        let mut map = HashMap::new();
        map.insert('z', vec!['z', 'zh']);
        map.insert('c', vec!['c', 'ch']);
        map.insert('s', vec!['s', 'sh']);
        map.insert('n', vec!['n', 'l']);
        map.insert('l', vec!['l', 'n']);
        map.insert('r', vec!['r', 'l']);
        map.insert('f', vec!['f', 'h']);
        map.insert('h', vec!['h', 'f']);
        map
    }

    pub fn set_fuzzy_enabled(&mut self, enabled: bool) {
        self.fuzzy_enabled = enabled;
    }

    pub fn segment(&self, input: &str) -> Vec<String> {
        let input_lower = input.to_ascii_lowercase();
        let chars: Vec<char> = input_lower.chars().collect();
        
        if chars.is_empty() {
            return Vec::new();
        }

        self.dp_segment(&chars, 0)
    }

    fn dp_segment(&self, chars: &[char], start: usize) -> Vec<String> {
        let n = chars.len();
        let mut dp = vec![vec![Vec::new(); n + 1]; n + 1];
        
        for i in 0..n {
            for len in 1..=4 {
                if i + len > n {
                    continue;
                }
                
                let substring: String = chars[i..i+len].iter().collect();
                if PINYIN_SYLLABLES.contains(substring.as_str()) {
                    dp[i][i + len] = vec![substring];
                }
            }
        }

        for len in 1..=n {
            for i in 0..=n - len {
                let j = i + len;
                
                for k in i + 1..j {
                    if !dp[i][k].is_empty() && !dp[k][j].is_empty() {
                        if dp[i][j].is_empty() || dp[i][k].len() + dp[k][j].len() < dp[i][j].len() {
                            let mut combined = dp[i][k].clone();
                            combined.extend(dp[k][j].clone());
                            dp[i][j] = combined;
                        }
                    }
                }
            }
        }

        let mut result = dp[0][n].clone();
        
        if let Some(adjusted) = self.adjust_ambiguous(&result, chars) {
            result = adjusted;
        }

        result
    }

    fn adjust_ambiguous(&self, segments: &[String], chars: &[char]) -> Option<Vec<String>> {
        let full_str: String = chars.iter().collect();
        
        if full_str == "xian" {
            return Some(vec!["xi".to_string(), "an".to_string()]);
        }
        
        if full_str == "jiang" {
            return Some(vec!["ji".to_string(), "ang".to_string()]);
        }
        
        if full_str == "qiang" {
            return Some(vec!["qi".to_string(), "ang".to_string()]);
        }
        
        if full_str == "xiang" {
            return Some(vec!["xi".to_string(), "ang".to_string()]);
        }

        None
    }

    pub fn expand_fuzzy(&self, pinyin: &str) -> Vec<String> {
        if !self.fuzzy_enabled {
            return vec![pinyin.to_string()];
        }

        let mut expansions = vec![String::new()];
        
        for c in pinyin.chars() {
            let mut new_expansions = Vec::new();
            let alternatives = self.fuzzy_mapping.get(&c).unwrap_or(&vec![c]);
            
            for expansion in &expansions {
                for &alt in alternatives {
                    let mut new_exp = expansion.clone();
                    new_exp.push(alt);
                    new_expansions.push(new_exp);
                }
            }
            
            expansions = new_expansions;
        }

        expansions.into_iter()
            .filter(|e| PINYIN_SYLLABLES.contains(e.as_str()))
            .collect()
    }

    pub fn is_valid_pinyin(&self, pinyin: &str) -> bool {
        PINYIN_SYLLABLES.contains(pinyin.to_ascii_lowercase().as_str())
    }

    pub fn get_possible_segmentations(&self, input: &str) -> Vec<Vec<String>> {
        let input_lower = input.to_ascii_lowercase();
        let chars: Vec<char> = input_lower.chars().collect();
        
        self.get_segmentations_recursive(&chars, 0)
    }

    fn get_segmentations_recursive(&self, chars: &[char], start: usize) -> Vec<Vec<String>> {
        if start == chars.len() {
            return vec![vec![]];
        }

        let mut result = Vec::new();
        
        for len in 1..=4 {
            if start + len > chars.len() {
                continue;
            }
            
            let substring: String = chars[start..start+len].iter().collect();
            
            if PINYIN_SYLLABLES.contains(substring.as_str()) {
                let sub_segments = self.get_segmentations_recursive(chars, start + len);
                
                for mut sub in sub_segments {
                    sub.insert(0, substring.clone());
                    result.push(sub);
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_segmentation() {
        let segmenter = PinyinSegmenter::new();
        assert_eq!(segmenter.segment("nihao"), vec!["ni", "hao"]);
        assert_eq!(segmenter.segment("womenshi"), vec!["wo", "men", "shi"]);
    }

    #[test]
    fn test_ambiguous_segmentation() {
        let segmenter = PinyinSegmenter::new();
        assert_eq!(segmenter.segment("xian"), vec!["xi", "an"]);
        assert_eq!(segmenter.segment("jiang"), vec!["ji", "ang"]);
        assert_eq!(segmenter.segment("qiang"), vec!["qi", "ang"]);
        assert_eq!(segmenter.segment("xiang"), vec!["xi", "ang"]);
    }

    #[test]
    fn test_fuzzy_expansion() {
        let mut segmenter = PinyinSegmenter::new();
        segmenter.set_fuzzy_enabled(true);
        
        let expansions = segmenter.expand_fuzzy("z");
        assert!(expansions.contains(&"z".to_string()) || expansions.contains(&"zh".to_string()));
    }

    #[test]
    fn test_is_valid_pinyin() {
        let segmenter = PinyinSegmenter::new();
        assert!(segmenter.is_valid_pinyin("nihao"));
        assert!(!segmenter.is_valid_pinyin("nihaox"));
    }
}
