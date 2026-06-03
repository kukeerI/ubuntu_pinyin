use std::collections::{HashMap, HashSet, VecDeque};

/// 拼音音节切分模块
/// 使用有向无环图 (DAG) 算法进行拼音切分

/// 全局拼音音节表（无声调）
lazy_static::lazy_static! {
    pub static ref PINYIN_SYLLABLES: HashSet<&'static str> = {
        let mut set = HashSet::new();
        // 单韵母
        set.insert("a");
        set.insert("e");
        set.insert("i");
        set.insert("o");
        set.insert("u");
        set.insert("v");
        
        // 复韵母
        set.insert("ai");
        set.insert("ao");
        set.insert("ou");
        set.insert("ei");
        set.insert("ie");
        set.insert("iu");
        set.insert("ui");
        set.insert("ua");
        set.insert("uo");
        set.insert("uai");
        set.insert("ue");
        set.insert("ve");
        set.insert("iao");
        set.insert("ian");
        set.insert("iang");
        set.insert("iong");
        set.insert("in");
        set.insert("ing");
        set.insert("uan");
        set.insert("uang");
        set.insert("un");
        set.insert("ong");
        set.insert("ang");
        set.insert("an");
        set.insert("en");
        set.insert("eng");
        set.insert("er");
        
        // 声母+韵母组合
        // b
        set.insert("ba"); set.insert("bai"); set.insert("ban"); set.insert("bang"); set.insert("bao");
        set.insert("bei"); set.insert("ben"); set.insert("beng"); set.insert("bi"); set.insert("bian");
        set.insert("biao"); set.insert("bie"); set.insert("bin"); set.insert("bing"); set.insert("bo");
        set.insert("bu");
        // p
        set.insert("pa"); set.insert("pai"); set.insert("pan"); set.insert("pang"); set.insert("pao");
        set.insert("pei"); set.insert("pen"); set.insert("peng"); set.insert("pi"); set.insert("pian");
        set.insert("piao"); set.insert("pie"); set.insert("pin"); set.insert("ping"); set.insert("po");
        set.insert("pu");
        // m
        set.insert("ma"); set.insert("mai"); set.insert("man"); set.insert("mang"); set.insert("mao");
        set.insert("mei"); set.insert("men"); set.insert("meng"); set.insert("mi"); set.insert("mian");
        set.insert("miao"); set.insert("mie"); set.insert("min"); set.insert("ming"); set.insert("mo");
        set.insert("mu");
        // f
        set.insert("fa"); set.insert("fan"); set.insert("fang"); set.insert("fei"); set.insert("fen");
        set.insert("feng"); set.insert("fo"); set.insert("fu");
        // d
        set.insert("da"); set.insert("dai"); set.insert("dan"); set.insert("dang"); set.insert("dao");
        set.insert("de"); set.insert("deng"); set.insert("di"); set.insert("dian"); set.insert("diao");
        set.insert("die"); set.insert("ding"); set.insert("diu"); set.insert("dong"); set.insert("dou");
        set.insert("du"); set.insert("duan"); set.insert("dui"); set.insert("dun");
        // t
        set.insert("ta"); set.insert("tai"); set.insert("tan"); set.insert("tang"); set.insert("tao");
        set.insert("te"); set.insert("teng"); set.insert("ti"); set.insert("tian"); set.insert("tiao");
        set.insert("tie"); set.insert("ting"); set.insert("tong"); set.insert("tou"); set.insert("tu");
        set.insert("tuan"); set.insert("tui"); set.insert("tun");
        // n
        set.insert("na"); set.insert("nai"); set.insert("nan"); set.insert("nang"); set.insert("nao");
        set.insert("ne"); set.insert("nei"); set.insert("nen"); set.insert("neng"); set.insert("ni");
        set.insert("nian"); set.insert("niao"); set.insert("nie"); set.insert("nin"); set.insert("ning");
        set.insert("niu"); set.insert("nong"); set.insert("nu"); set.insert("nuan"); set.insert("nui");
        set.insert("nun"); set.insert("nuo");
        // l
        set.insert("la"); set.insert("lai"); set.insert("lan"); set.insert("lang"); set.insert("lao");
        set.insert("le"); set.insert("lei"); set.insert("leng"); set.insert("li"); set.insert("lian");
        set.insert("liao"); set.insert("lie"); set.insert("lin"); set.insert("ling"); set.insert("liu");
        set.insert("long"); set.insert("lou"); set.insert("lu"); set.insert("luan"); set.insert("lue");
        set.insert("lun"); set.insert("luo");
        // g
        set.insert("ga"); set.insert("gai"); set.insert("gan"); set.insert("gang"); set.insert("gao");
        set.insert("ge"); set.insert("gei"); set.insert("gen"); set.insert("geng"); set.insert("gong");
        set.insert("gou"); set.insert("gu"); set.insert("gua"); set.insert("guai"); set.insert("guan");
        set.insert("guang"); set.insert("gui"); set.insert("gun"); set.insert("guo");
        // k
        set.insert("ka"); set.insert("kai"); set.insert("kan"); set.insert("kang"); set.insert("kao");
        set.insert("ke"); set.insert("ken"); set.insert("keng"); set.insert("kong"); set.insert("kou");
        set.insert("ku"); set.insert("kua"); set.insert("kuai"); set.insert("kuan"); set.insert("kuang");
        set.insert("kui"); set.insert("kun"); set.insert("kuo");
        // h
        set.insert("ha"); set.insert("hai"); set.insert("han"); set.insert("hang"); set.insert("hao");
        set.insert("he"); set.insert("hei"); set.insert("hen"); set.insert("heng"); set.insert("hong");
        set.insert("hou"); set.insert("hu"); set.insert("hua"); set.insert("huai"); set.insert("huan");
        set.insert("huang"); set.insert("hui"); set.insert("hun"); set.insert("huo");
        // j
        set.insert("ji"); set.insert("jia"); set.insert("jian"); set.insert("jiang"); set.insert("jiao");
        set.insert("jie"); set.insert("jin"); set.insert("jing"); set.insert("jiu"); set.insert("ju");
        set.insert("juan"); set.insert("jue"); set.insert("jun");
        // q
        set.insert("qi"); set.insert("qia"); set.insert("qian"); set.insert("qiang"); set.insert("qiao");
        set.insert("qie"); set.insert("qin"); set.insert("qing"); set.insert("qiu"); set.insert("qu");
        set.insert("quan"); set.insert("que"); set.insert("qun");
        // x
        set.insert("xi"); set.insert("xia"); set.insert("xian"); set.insert("xiang"); set.insert("xiao");
        set.insert("xie"); set.insert("xin"); set.insert("xing"); set.insert("xiu"); set.insert("xu");
        set.insert("xuan"); set.insert("xue"); set.insert("xun");
        // zh
        set.insert("zha"); set.insert("zhai"); set.insert("zhan"); set.insert("zhang"); set.insert("zhao");
        set.insert("zhe"); set.insert("zhei"); set.insert("zhen"); set.insert("zheng"); set.insert("zhi");
        set.insert("zhong"); set.insert("zhou"); set.insert("zhu"); set.insert("zhua"); set.insert("zhuai");
        set.insert("zhuan"); set.insert("zhuang"); set.insert("zhui"); set.insert("zhun"); set.insert("zhuo");
        // ch
        set.insert("cha"); set.insert("chai"); set.insert("chan"); set.insert("chang"); set.insert("chao");
        set.insert("che"); set.insert("chen"); set.insert("cheng"); set.insert("chi"); set.insert("chong");
        set.insert("chou"); set.insert("chu"); set.insert("chua"); set.insert("chuai"); set.insert("chuan");
        set.insert("chuang"); set.insert("chui"); set.insert("chun"); set.insert("chuo");
        // sh
        set.insert("sha"); set.insert("shai"); set.insert("shan"); set.insert("shang"); set.insert("shao");
        set.insert("she"); set.insert("shei"); set.insert("shen"); set.insert("sheng"); set.insert("shi");
        set.insert("shou"); set.insert("shu"); set.insert("shua"); set.insert("shuai"); set.insert("shuan");
        set.insert("shuang"); set.insert("shui"); set.insert("shun"); set.insert("shuo");
        // r
        set.insert("ran"); set.insert("rang"); set.insert("rao"); set.insert("re"); set.insert("ren");
        set.insert("reng"); set.insert("ri"); set.insert("rong"); set.insert("rou"); set.insert("ru");
        set.insert("ruan"); set.insert("rui"); set.insert("run"); set.insert("ruo");
        // z
        set.insert("za"); set.insert("zai"); set.insert("zan"); set.insert("zang"); set.insert("zao");
        set.insert("ze"); set.insert("zei"); set.insert("zen"); set.insert("zeng"); set.insert("zi");
        set.insert("zong"); set.insert("zou"); set.insert("zu"); set.insert("zuan"); set.insert("zui");
        set.insert("zun"); set.insert("zuo");
        // c
        set.insert("ca"); set.insert("cai"); set.insert("can"); set.insert("cang"); set.insert("cao");
        set.insert("ce"); set.insert("cen"); set.insert("ceng"); set.insert("ci"); set.insert("cong");
        set.insert("cou"); set.insert("cu"); set.insert("cuan"); set.insert("cui"); set.insert("cun");
        set.insert("cuo");
        // s
        set.insert("sa"); set.insert("sai"); set.insert("san"); set.insert("sang"); set.insert("sao");
        set.insert("se"); set.insert("sen"); set.insert("seng"); set.insert("si"); set.insert("song");
        set.insert("sou"); set.insert("su"); set.insert("suan"); set.insert("sui"); set.insert("sun");
        set.insert("suo");
        set
    };
}

/// 切分路径节点
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentNode {
    /// 当前位置
    pub position: usize,
    /// 当前音节（None 表示未完成）
    pub syllable: Option<String>,
    /// 前驱节点索引（用于回溯路径）
    pub prev_index: Option<usize>,
}

/// 切分结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentResult {
    /// 已完成的切分路径列表
    pub complete_paths: Vec<Vec<String>>,
    /// 未完成的部分（用户正在输入的拼音）
    pub incomplete_part: String,
}

/// 拼音切分器
pub struct PinyinSegmenter;

impl PinyinSegmenter {
    /// 切分拼音字符串，返回所有可能的切分路径
    pub fn segment(input: &str) -> SegmentResult {
        let input = input.to_lowercase();
        let n = input.len();
        
        if n == 0 {
            return SegmentResult {
                complete_paths: vec![],
                incomplete_part: String::new(),
            };
        }
        
        // 构建 DAG：每个位置存储可能的音节结束位置和音节内容
        let mut dag: Vec<Vec<(usize, String)>> = vec![vec![]; n + 1];
        
        // 最长拼音音节长度为 6（如 zhuang, shuang）
        let max_syllable_len = 6;
        
        for i in 0..n {
            // 尝试从位置 i 开始的各种可能长度的音节
            for len in 1..=max_syllable_len {
                if i + len > n {
                    break;
                }
                
                let substring = &input[i..i + len];
                if PINYIN_SYLLABLES.contains(substring) {
                    dag[i].push((i + len, substring.to_string()));
                }
            }
        }
        
        // 使用 BFS 找到所有从 0 到某个位置的完整路径
        // 同时找到最长的完整切分位置
        let mut complete_paths = Vec::new();
        let mut max_complete_pos = 0;
        
        // 存储路径：(当前位置, 路径)
        let mut queue = VecDeque::new();
        queue.push_back((0, Vec::new()));
        
        while let Some((pos, path)) = queue.pop_front() {
            if pos == n {
                // 完全匹配
                complete_paths.push(path);
                max_complete_pos = n;
                continue;
            }
            
            // 检查是否有更长的完整路径
            if pos > max_complete_pos {
                max_complete_pos = pos;
            }
            
            // 遍历所有可能的下一个音节
            for &(next_pos, ref syllable) in &dag[pos] {
                let mut new_path = path.clone();
                new_path.push(syllable.clone());
                queue.push_back((next_pos, new_path));
            }
        }
        
        // 如果没有找到任何路径，尝试找最长的前缀匹配
        if complete_paths.is_empty() && max_complete_pos == 0 {
            // 尝试逐步缩短找到最长的有效前缀
            for pos in (1..=n).rev() {
                if PinyinSegmenter::has_valid_segmentation(&input[0..pos]) {
                    max_complete_pos = pos;
                    break;
                }
            }
        }
        
        // 获取所有到达 max_complete_pos 的路径
        let mut valid_paths = Vec::new();
        let mut queue2 = VecDeque::new();
        queue2.push_back((0, Vec::new()));
        
        while let Some((pos, path)) = queue2.pop_front() {
            if pos == max_complete_pos {
                valid_paths.push(path);
                continue;
            }
            
            for &(next_pos, ref syllable) in &dag[pos] {
                if next_pos <= max_complete_pos {
                    let mut new_path = path.clone();
                    new_path.push(syllable.clone());
                    queue2.push_back((next_pos, new_path));
                }
            }
        }
        
        // 如果没有有效路径但有部分输入，返回空路径和未完成部分
        let incomplete_part = if max_complete_pos < n {
            input[max_complete_pos..].to_string()
        } else {
            String::new()
        };
        
        SegmentResult {
            complete_paths: valid_paths,
            incomplete_part,
        }
    }
    
    /// 检查字符串是否有有效的切分
    fn has_valid_segmentation(s: &str) -> bool {
        let n = s.len();
        let mut dp = vec![false; n + 1];
        dp[0] = true;
        
        for i in 0..n {
            if dp[i] {
                for len in 1..=6 {
                    if i + len <= n {
                        let substring = &s[i..i + len];
                        if PINYIN_SYLLABLES.contains(substring) {
                            dp[i + len] = true;
                        }
                    }
                }
            }
        }
        
        dp[n]
    }
    
    /// 获取所有可能的切分路径（仅完整路径）
    pub fn get_all_paths(input: &str) -> Vec<Vec<String>> {
        let result = Self::segment(input);
        result.complete_paths
    }
    
    /// 获取最佳切分路径（第一个路径，通常是最短音节数的）
    pub fn get_best_path(input: &str) -> Option<Vec<String>> {
        let result = Self::segment(input);
        if result.complete_paths.is_empty() {
            None
        } else {
            // 返回音节数最少的路径（倾向于更长的音节）
            result.complete_paths
                .into_iter()
                .min_by_key(|path| path.len())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_xian_ambiguity() {
        // "xian" 可以切分为 ["xi", "an"] 或 ["xian"]
        let result = PinyinSegmenter::segment("xian");
        assert!(result.incomplete_part.is_empty());
        assert_eq!(result.complete_paths.len(), 2);
        
        let paths: HashSet<Vec<String>> = result.complete_paths.into_iter().collect();
        assert!(paths.contains(&vec!["xi".to_string(), "an".to_string()]));
        assert!(paths.contains(&vec!["xian".to_string()]));
    }
    
    #[test]
    fn test_fangan() {
        // "fangan" -> ["fang", "an"] 或 ["fan", "gan"]
        let result = PinyinSegmenter::segment("fangan");
        assert!(result.incomplete_part.is_empty());
        assert_eq!(result.complete_paths.len(), 2);
        
        let paths: HashSet<Vec<String>> = result.complete_paths.into_iter().collect();
        assert!(paths.contains(&vec!["fang".to_string(), "an".to_string()]));
        assert!(paths.contains(&vec!["fan".to_string(), "gan".to_string()]));
    }
    
    #[test]
    fn test_changjiang() {
        // "changjiang" -> ["chang", "jiang"]
        let result = PinyinSegmenter::segment("changjiang");
        assert!(result.incomplete_part.is_empty());
        assert_eq!(result.complete_paths.len(), 1);
        assert_eq!(result.complete_paths[0], vec!["chang".to_string(), "jiang".to_string()]);
    }
    
    #[test]
    fn test_woaibeijing() {
        // "woaibeijing" -> ["wo", "ai", "bei", "jing"]
        let result = PinyinSegmenter::segment("woaibeijing");
        assert!(result.incomplete_part.is_empty());
        assert_eq!(result.complete_paths.len(), 1);
        assert_eq!(
            result.complete_paths[0],
            vec!["wo".to_string(), "ai".to_string(), "bei".to_string(), "jing".to_string()]
        );
    }
    
    #[test]
    fn test_incomplete_input() {
        // "woaibei" -> ["wo", "ai", "bei"] (完整)
        let result = PinyinSegmenter::segment("woaibei");
        assert!(result.incomplete_part.is_empty());
        assert_eq!(result.complete_paths.len(), 1);
        
        // "woaibej" -> ["wo", "ai", "be"] + "j" (未完成)
        let result = PinyinSegmenter::segment("woaibej");
        assert_eq!(result.incomplete_part, "j");
        assert_eq!(result.complete_paths.len(), 1);
        assert_eq!(result.complete_paths[0], vec!["wo".to_string(), "ai".to_string(), "be".to_string()]);
        
        // "j" -> 无完整路径，未完成部分为 "j"
        let result = PinyinSegmenter::segment("j");
        assert_eq!(result.incomplete_part, "j");
        assert!(result.complete_paths.is_empty());
    }
    
    #[test]
    fn test_simple_syllables() {
        // 单音节
        let result = PinyinSegmenter::segment("a");
        assert!(result.incomplete_part.is_empty());
        assert_eq!(result.complete_paths, vec![vec!["a".to_string()]]);
        
        // 双音节
        let result = PinyinSegmenter::segment("ai");
        assert!(result.incomplete_part.is_empty());
        assert_eq!(result.complete_paths, vec![vec!["ai".to_string()]]);
        
        // 三音节组合
        let result = PinyinSegmenter::segment("aba");
        assert!(result.incomplete_part.is_empty());
        assert_eq!(result.complete_paths, vec![vec!["a".to_string(), "ba".to_string()]]);
    }
    
    #[test]
    fn test_complex_ambiguity() {
        // "anqi" -> ["an", "qi"] 或 ["a", "n", "qi"] 或 ["a", "nq", "i"] (但 nq 不是合法音节)
        let result = PinyinSegmenter::segment("anqi");
        assert!(result.incomplete_part.is_empty());
        
        let paths: HashSet<Vec<String>> = result.complete_paths.into_iter().collect();
        assert!(paths.contains(&vec!["an".to_string(), "qi".to_string()]));
        assert!(paths.contains(&vec!["a".to_string(), "n".to_string(), "qi".to_string()]));
    }
    
    #[test]
    fn test_get_best_path() {
        // "xian" 的最佳路径应该是 ["xian"]（音节数最少）
        let path = PinyinSegmenter::get_best_path("xian");
        assert_eq!(path, Some(vec!["xian".to_string()]));
        
        // "fangan" 的最佳路径应该是 ["fang", "an"] 或 ["fan", "gan"]（音节数相同）
        let path = PinyinSegmenter::get_best_path("fangan");
        assert!(path.is_some());
        assert_eq!(path.unwrap().len(), 2);
    }
    
    #[test]
    fn test_empty_input() {
        let result = PinyinSegmenter::segment("");
        assert!(result.complete_paths.is_empty());
        assert!(result.incomplete_part.is_empty());
    }
    
    #[test]
    fn test_invalid_input() {
        // 完全无效的输入
        let result = PinyinSegmenter::segment("zzzz");
        assert_eq!(result.incomplete_part, "zzzz");
        assert!(result.complete_paths.is_empty());
        
        // 部分有效，部分无效
        let result = PinyinSegmenter::segment("woaizzz");
        assert_eq!(result.incomplete_part, "zzz");
        assert_eq!(result.complete_paths, vec![vec!["wo".to_string(), "ai".to_string()]]);
    }
}
