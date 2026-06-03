use std::collections::{HashMap, HashSet};

use crate::dictionary::SystemDict;
use crate::pinyin::PinyinSegmenter;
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
    segmenter: PinyinSegmenter,
}

impl PinyinEngine {
    pub fn new() -> Self {
        let mut engine = PinyinEngine {
            dict: SystemDict::new(),
            user_db: UserDb::new().unwrap_or_else(|_| {
                UserDb::new().unwrap()
            }),
            decoder: Decoder::new(),
            segmenter: PinyinSegmenter::new(),
        };
        
        engine.init_decoder_with_bigrams();
        
        engine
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
        self.segmenter.segment(input)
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