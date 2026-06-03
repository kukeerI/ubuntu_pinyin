use std::collections::{HashMap, HashSet};

use crate::dictionary::WordEntry;

#[derive(Debug, Clone)]
pub struct DagNode {
    pub word: String,
    pub start_idx: usize,
    pub end_idx: usize,
    pub log_prob: f64,
    pub parent_index: Option<usize>,
}

#[derive(Debug, Clone)]
struct ViterbiState {
    score: f64,
    prev_node_idx: Option<usize>,
}

pub struct Decoder {
    bigram_counts: HashMap<String, HashMap<String, u32>>,
    total_counts: HashMap<String, u32>,
    laplace_smoothing: f64,
}

impl Decoder {
    pub fn new() -> Self {
        Decoder {
            bigram_counts: HashMap::new(),
            total_counts: HashMap::new(),
            laplace_smoothing: 0.001,
        }
    }
    
    pub fn decode(&self, input_pinyin: &str, graph: Vec<Vec<DagNode>>) -> Vec<String> {
        if graph.is_empty() {
            return vec![];
        }
        
        let num_layers = graph.len();
        let mut dp: Vec<Vec<ViterbiState>> = Vec::with_capacity(num_layers);
        
        for layer_idx in 0..num_layers {
            let layer = &graph[layer_idx];
            let mut states = Vec::with_capacity(layer.len());
            
            for (node_idx, node) in layer.iter().enumerate() {
                if layer_idx == 0 {
                    let score = node.log_prob;
                    states.push(ViterbiState {
                        score,
                        prev_node_idx: None,
                    });
                } else {
                    let prev_layer = &graph[layer_idx - 1];
                    let mut max_score = f64::NEG_INFINITY;
                    let mut best_prev_idx = None;
                    
                    for (prev_node_idx, prev_node) in prev_layer.iter().enumerate() {
                        let transition_prob = self.get_transition_prob(&prev_node.word, &node.word);
                        let prev_score = dp[layer_idx - 1][prev_node_idx].score;
                        let total_score = prev_score + transition_prob + node.log_prob;
                        
                        if total_score > max_score {
                            max_score = total_score;
                            best_prev_idx = Some(prev_node_idx);
                        }
                    }
                    
                    states.push(ViterbiState {
                        score: max_score,
                        prev_node_idx: best_prev_idx,
                    });
                }
            }
            
            dp.push(states);
        }
        
        self.backtrack(&graph, &dp)
    }
    
    fn get_transition_prob(&self, prev_word: &str, curr_word: &str) -> f64 {
        let key = format!("{} {}", prev_word, curr_word);
        
        if let Some(transitions) = self.bigram_counts.get(prev_word) {
            if let Some(&count) = transitions.get(curr_word) {
                if let Some(&total) = self.total_counts.get(prev_word) {
                    let prob = (count as f64 + self.laplace_smoothing) / 
                              (total as f64 + self.laplace_smoothing * 10000.0);
                    return prob.ln();
                }
            }
        }
        
        self.laplace_smoothing.ln()
    }
    
    fn backtrack(&self, graph: &[Vec<DagNode>], dp: &[Vec<ViterbiState>]) -> Vec<String> {
        let num_layers = graph.len();
        if num_layers == 0 {
            return vec![];
        }
        
        let last_layer = &graph[num_layers - 1];
        let last_states = &dp[num_layers - 1];
        
        let mut max_score = f64::NEG_INFINITY;
        let mut best_idx = 0;
        
        for (idx, state) in last_states.iter().enumerate() {
            if state.score > max_score {
                max_score = state.score;
                best_idx = idx;
            }
        }
        
        let mut result = Vec::new();
        let mut curr_idx = best_idx;
        
        for layer_idx in (0..num_layers).rev() {
            let node = &graph[layer_idx][curr_idx];
            result.push(node.word.clone());
            
            if let Some(prev_idx) = dp[layer_idx][curr_idx].prev_node_idx {
                curr_idx = prev_idx;
            } else {
                break;
            }
        }
        
        result.reverse();
        result
    }
    
    pub fn build_dag(
        &self,
        pinyin_segments: &[String],
        dict: &crate::dictionary::SystemDict,
    ) -> Vec<Vec<DagNode>> {
        let num_segments = pinyin_segments.len();
        let mut graph = Vec::with_capacity(num_segments + 1);
        
        for end in 1..=num_segments {
            let mut layer = Vec::new();
            
            for start in 0..end {
                let pinyin_slice = &pinyin_segments[start..end];
                let pinyin_str = pinyin_slice.join(" ");
                
                let entries = dict.lookup(&pinyin_str);
                
                for entry in entries {
                    let freq = entry.frequency as f64;
                    let total_freq: f64 = 10000.0;
                    let emission_prob = (freq / total_freq).ln();
                    
                    layer.push(DagNode {
                        word: entry.text,
                        start_idx: start,
                        end_idx: end,
                        log_prob: emission_prob,
                        parent_index: None,
                    });
                }
            }
            
            graph.push(layer);
        }
        
        graph
    }
    
    pub fn train_bigram(&mut self, sentence: &[&str]) {
        for i in 0..sentence.len() - 1 {
            let prev = sentence[i];
            let curr = sentence[i + 1];
            
            *self.total_counts.entry(prev.to_string()).or_insert(0) += 1;
            *self.bigram_counts
                .entry(prev.to_string())
                .or_insert_with(HashMap::new)
                .entry(curr.to_string())
                .or_insert(0) += 1;
        }
    }
}