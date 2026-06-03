use fst::{Map, MapBuilder, Set, SetBuilder};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process;

struct DictEntry {
    word: String,
    pinyin: String,
    weight: u32,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <dict-file-or-dir>", args[0]);
        eprintln!("Example 1 (directory): {} ~/rime-ice/dictionaries", args[0]);
        eprintln!("Example 2 (txt file): {} /path/to/dict.txt", args[0]);
        process::exit(1);
    }

    let input_path = Path::new(&args[1]);
    
    if !input_path.exists() {
        eprintln!("Error: Path does not exist: {}", input_path.display());
        process::exit(1);
    }

    println!("🚀 Starting FST dictionary build process...");
    
    let mut all_entries = Vec::new();
    
    if input_path.is_dir() {
        // 处理 Rime-ice 目录
        process_rime_directory(input_path, &mut all_entries);
    } else {
        // 处理单个文件
        let ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match ext {
            "txt" => {
                println!("📖 Processing TXT dict: {}", input_path.display());
                let entries = parse_txt_dict(input_path);
                all_entries.extend(entries);
                println!("   Loaded {} entries", all_entries.len());
            }
            "yaml" | "yml" => {
                println!("📖 Processing YAML dict: {}", input_path.display());
                let entries = parse_yaml_dict(input_path);
                all_entries.extend(entries);
                println!("   Loaded {} entries", all_entries.len());
            }
            _ => {
                eprintln!("Error: Unsupported file type: {}", ext);
                process::exit(1);
            }
        }
    }

    if all_entries.is_empty() {
        eprintln!("Error: No entries found in input");
        process::exit(1);
    }

    // 去重并合并权重
    println!("🔄 Deduplicating entries and merging weights...");
    let deduplicated = deduplicate_entries(&all_entries);
    println!("   {} unique entries after deduplication", deduplicated.len());

    // 构建 FST 词典
    println!("🏗️ Building FST dictionary...");
    let output_dir = PathBuf::from("./assets");
    if !output_dir.exists() {
        fs::create_dir_all(&output_dir).expect("Failed to create output directory");
    }

    let fst_path = output_dir.join("pinyin_dict.fst");
    build_fst_index(&deduplicated, &fst_path).expect("Failed to build FST index");
    println!("✅ FST dictionary saved to {}", fst_path.display());

    // 构建拼音到词语的映射数据
    let map_path = output_dir.join("pinyin_word_map.bin");
    build_pinyin_word_map(&deduplicated, &map_path).expect("Failed to build pinyin-word map");
    println!("✅ Pinyin-word map saved to {}", map_path.display());

    // 构建单字集合
    let char_set_path = output_dir.join("single_chars.set");
    build_single_char_set(&deduplicated, &char_set_path).expect("Failed to build single char set");
    println!("✅ Single character set saved to {}", char_set_path.display());

    // 生成统计信息
    print_statistics(&deduplicated);

    println!("\n🎉 Dictionary build completed successfully!");
}

fn process_rime_directory(rime_dir: &Path, all_entries: &mut Vec<DictEntry>) {
    // 处理单字词频文件
    let single_char_file = rime_dir.join("8105.dict.yaml");
    if single_char_file.exists() {
        println!("📖 Processing single character dict: {}", single_char_file.display());
        let entries = parse_yaml_dict(&single_char_file);
        all_entries.extend(entries);
        println!("   Loaded {} single character entries", all_entries.len());
    } else {
        eprintln!("⚠️  Warning: {} not found, skipping", single_char_file.display());
    }
    
    // 处理核心词组文件
    let base_file = rime_dir.join("base.dict.yaml");
    if base_file.exists() {
        println!("📖 Processing base phrase dict: {}", base_file.display());
        let entries = parse_yaml_dict(&base_file);
        all_entries.extend(entries);
        println!("   Loaded {} phrase entries, total: {}", entries.len(), all_entries.len());
    } else {
        eprintln!("⚠️  Warning: {} not found, skipping", base_file.display());
    }
    
    // 处理扩展词组文件
    let extra_files = [
        "extracted.dict.yaml",
        "luna_pinyin.extended.dict.yaml",
        "luna_pinyin.computer.dict.yaml",
        "luna_pinyin.jyutping.dict.yaml",
    ];
    
    for file_name in &extra_files {
        let file_path = rime_dir.join(file_name);
        if file_path.exists() {
            println!("📖 Processing {}: {}", file_name, file_path.display());
            let entries = parse_yaml_dict(&file_path);
            all_entries.extend(entries);
            println!("   Loaded {} entries, total: {}", entries.len(), all_entries.len());
        }
    }
}

fn parse_txt_dict(file_path: &Path) -> Vec<DictEntry> {
    let file = File::open(file_path).expect("Failed to open file");
    let reader = BufReader::new(file);
    
    let mut entries = Vec::new();
    
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let trimmed = line.trim();
        
        // 跳过空行和注释
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        
        // 解析格式：词汇\t拼音\t权重
        let parts: Vec<&str> = trimmed.split('\t').collect();
        if parts.len() >= 2 {
            let word = parts[0].trim().to_string();
            let pinyin = parts[1].trim().to_string();
            let weight: u32 = if parts.len() >= 3 {
                parts[2].trim().parse().unwrap_or(1000)
            } else {
                // 根据词长计算默认权重
                let base_weight = match word.len() {
                    1 => 800,
                    2 => 1000,
                    3 => 1200,
                    4 => 1400,
                    _ => 1600,
                };
                base_weight
            };
            
            // 清理拼音（移除空格和声调）
            let clean_pinyin = clean_pinyin(&pinyin);
            
            if !word.is_empty() && !clean_pinyin.is_empty() {
                entries.push(DictEntry {
                    word,
                    pinyin: clean_pinyin,
                    weight,
                });
            }
        }
    }
    
    entries
}

fn parse_yaml_dict(file_path: &Path) -> Vec<DictEntry> {
    let file = File::open(file_path).expect("Failed to open file");
    let reader = BufReader::new(file);
    
    let mut entries = Vec::new();
    let mut in_data_section = false;
    
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let trimmed = line.trim();
        
        // 跳过空行和注释
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        
        // 检测数据段开始
        if trimmed == "..." {
            in_data_section = true;
            continue;
        }
        
        if !in_data_section {
            continue;
        }
        
        // 解析格式：词汇\t拼音\t权重
        let parts: Vec<&str> = trimmed.split('\t').collect();
        if parts.len() >= 2 {
            let word = parts[0].trim().to_string();
            let pinyin = parts[1].trim().to_string();
            let weight: u32 = if parts.len() >= 3 {
                parts[2].trim().parse().unwrap_or(1000)
            } else {
                let base_weight = match word.len() {
                    1 => 800,
                    2 => 1000,
                    3 => 1200,
                    4 => 1400,
                    _ => 1600,
                };
                base_weight
            };
            
            let clean_pinyin = clean_pinyin(&pinyin);
            
            if !word.is_empty() && !clean_pinyin.is_empty() {
                entries.push(DictEntry {
                    word,
                    pinyin: clean_pinyin,
                    weight,
                });
            }
        }
    }
    
    entries
}

fn clean_pinyin(pinyin: &str) -> String {
    let mut result = String::new();
    for c in pinyin.chars() {
        if c.is_ascii_alphabetic() {
            result.push(c.to_ascii_lowercase());
        }
    }
    result
}

fn deduplicate_entries(entries: &[DictEntry]) -> Vec<DictEntry> {
    let mut map: HashMap<(String, String), u32> = HashMap::new();
    
    for entry in entries {
        let key = (entry.word.clone(), entry.pinyin.clone());
        let weight = map.entry(key).or_insert(0);
        *weight = (*weight + entry.weight) / 2;
    }
    
    map.into_iter()
        .map(|((word, pinyin), weight)| DictEntry { word, pinyin, weight })
        .collect()
}

fn build_fst_index(entries: &[DictEntry], output_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(output_path)?;
    let mut builder = MapBuilder::new(file)?;
    
    let mut sorted_entries = entries.to_vec();
    sorted_entries.sort_by(|a, b| a.pinyin.cmp(&b.pinyin));
    
    for entry in &sorted_entries {
        builder.insert(&entry.pinyin, entry.weight as u64)?;
    }
    
    builder.finish()?;
    Ok(())
}

fn build_pinyin_word_map(entries: &[DictEntry], output_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut pinyin_map: HashMap<String, Vec<(String, u32)>> = HashMap::new();
    
    for entry in entries {
        pinyin_map.entry(entry.pinyin.clone())
            .or_insert_with(Vec::new)
            .push((entry.word.clone(), entry.weight));
    }
    
    let file = File::create(output_path)?;
    let mut writer = BufWriter::new(file);
    
    let count = pinyin_map.len() as u32;
    writer.write_all(&count.to_le_bytes())?;
    
    for (pinyin, words) in pinyin_map {
        let pinyin_len = pinyin.len() as u8;
        writer.write_all(&[pinyin_len])?;
        writer.write_all(pinyin.as_bytes())?;
        
        let word_count = words.len() as u16;
        writer.write_all(&word_count.to_le_bytes())?;
        
        for (word, weight) in words {
            let word_len = word.len() as u8;
            writer.write_all(&[word_len])?;
            writer.write_all(word.as_bytes())?;
            writer.write_all(&weight.to_le_bytes())?;
        }
    }
    
    Ok(())
}

fn build_single_char_set(entries: &[DictEntry], output_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut chars: HashSet<String> = HashSet::new();
    
    for entry in entries {
        if entry.word.len() == 1 {
            chars.insert(entry.word.clone());
        }
    }
    
    let file = File::create(output_path)?;
    let mut builder = SetBuilder::new(file)?;
    
    let mut sorted_chars: Vec<String> = chars.into_iter().collect();
    sorted_chars.sort();
    
    for ch in sorted_chars {
        builder.insert(&ch)?;
    }
    
    builder.finish()?;
    Ok(())
}

fn print_statistics(entries: &[DictEntry]) {
    let total_entries = entries.len();
    
    let single_chars = entries.iter().filter(|e| e.word.len() == 1).count();
    let two_chars = entries.iter().filter(|e| e.word.len() == 2).count();
    let three_chars = entries.iter().filter(|e| e.word.len() == 3).count();
    let four_chars = entries.iter().filter(|e| e.word.len() == 4).count();
    let longer = entries.iter().filter(|e| e.word.len() > 4).count();
    
    let unique_pinyins: HashSet<String> = entries.iter().map(|e| e.pinyin.clone()).collect();
    
    println!("\n📊 Statistics:");
    println!("  Total entries: {}", total_entries);
    println!("  Unique pinyin patterns: {}", unique_pinyins.len());
    println!("  Single characters: {}", single_chars);
    println!("  Two-character words: {}", two_chars);
    println!("  Three-character words: {}", three_chars);
    println!("  Four-character words: {}", four_chars);
    println!("  Longer phrases: {}", longer);
    
    let max_weight = entries.iter().map(|e| e.weight).max().unwrap_or(0);
    let min_weight = entries.iter().map(|e| e.weight).min().unwrap_or(0);
    let avg_weight: f64 = entries.iter().map(|e| e.weight as f64).sum::<f64>() / total_entries as f64;
    
    println!("  Weight range: {} - {}", min_weight, max_weight);
    println!("  Average weight: {:.1}", avg_weight);
}
