use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinyinConfig {
    pub general: GeneralConfig,
    pub fuzzy_pinyin: FuzzyPinyinConfig,
    pub candidate: CandidateConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub input_mode: InputMode,
    pub enable_fuzzy: bool,
    pub enable_double_pinyin: bool,
    pub user_dictionary_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputMode {
    FullPinyin,
    DoublePinyin,
    Mixed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FuzzyPinyinConfig {
    pub z_zh: bool,
    pub c_ch: bool,
    pub s_sh: bool,
    pub n_l: bool,
    pub f_h: bool,
    pub r_l: bool,
    pub an_ang: bool,
    pub en_eng: bool,
    pub in_ing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateConfig {
    pub max_candidates: usize,
    pub page_size: usize,
    pub sort_by_frequency: bool,
    pub show_pinyin: bool,
}

impl Default for PinyinConfig {
    fn default() -> Self {
        PinyinConfig {
            general: GeneralConfig {
                input_mode: InputMode::FullPinyin,
                enable_fuzzy: true,
                enable_double_pinyin: false,
                user_dictionary_path: "user_dict.db".to_string(),
            },
            fuzzy_pinyin: FuzzyPinyinConfig {
                z_zh: true,
                c_ch: true,
                s_sh: true,
                n_l: true,
                f_h: false,
                r_l: false,
                an_ang: false,
                en_eng: false,
                in_ing: false,
            },
            candidate: CandidateConfig {
                max_candidates: 9,
                page_size: 9,
                sort_by_frequency: true,
                show_pinyin: false,
            },
        }
    }
}

impl PinyinConfig {
    pub fn load_from_file(path: &str) -> Result<Self, ConfigError> {
        if !Path::new(path).exists() {
            let default = Self::default();
            default.save_to_file(path)?;
            return Ok(default);
        }

        let content = fs::read_to_string(path)?;
        let config: Self = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save_to_file(&self, path: &str) -> Result<(), ConfigError> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn get_fuzzy_mapping(&self) -> HashMap<char, Vec<char>> {
        let mut mapping = HashMap::new();
        
        if self.fuzzy_pinyin.z_zh {
            mapping.insert('z', vec!['z', 'zh']);
            mapping.insert('c', vec!['c', 'ch']);
            mapping.insert('s', vec!['s', 'sh']);
        }
        
        if self.fuzzy_pinyin.n_l {
            mapping.insert('n', vec!['n', 'l']);
            mapping.insert('l', vec!['l', 'n']);
        }
        
        if self.fuzzy_pinyin.f_h {
            mapping.insert('f', vec!['f', 'h']);
            mapping.insert('h', vec!['h', 'f']);
        }
        
        if self.fuzzy_pinyin.r_l {
            mapping.insert('r', vec!['r', 'l']);
        }
        
        mapping
    }
}

#[derive(Debug)]
pub enum ConfigError {
    IoError(std::io::Error),
    ParseError(toml::de::Error),
    SerializeError(toml::ser::Error),
}

impl From<std::io::Error> for ConfigError {
    fn from(err: std::io::Error) -> Self {
        ConfigError::IoError(err)
    }
}

impl From<toml::de::Error> for ConfigError {
    fn from(err: toml::de::Error) -> Self {
        ConfigError::ParseError(err)
    }
}

impl From<toml::ser::Error> for ConfigError {
    fn from(err: toml::ser::Error) -> Self {
        ConfigError::SerializeError(err)
    }
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ConfigError::IoError(e) => write!(f, "IO error: {}", e),
            ConfigError::ParseError(e) => write!(f, "Parse error: {}", e),
            ConfigError::SerializeError(e) => write!(f, "Serialize error: {}", e),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_default_config() {
        let config = PinyinConfig::default();
        assert!(config.general.enable_fuzzy);
        assert_eq!(config.candidate.max_candidates, 9);
    }

    #[test]
    fn test_save_load_config() {
        let mut config = PinyinConfig::default();
        config.candidate.max_candidates = 12;
        
        let temp_path = "/tmp/test_config.toml";
        config.save_to_file(temp_path).unwrap();
        
        let loaded = PinyinConfig::load_from_file(temp_path).unwrap();
        assert_eq!(loaded.candidate.max_candidates, 12);
        
        fs::remove_file(temp_path).unwrap();
    }
}
