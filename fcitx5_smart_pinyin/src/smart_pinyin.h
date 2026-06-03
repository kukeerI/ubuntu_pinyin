#ifndef SMART_PINYIN_H
#define SMART_PINYIN_H

#include <fcitx/inputmethodengine.h>
#include <fcitx/candidatelist.h>
#include <memory>
#include <string>
#include <vector>

extern "C" {
    // Flat C API for Smart Pinyin Engine
    // All functions use a global singleton engine instance
    
    /// Initialize the engine and load FST dictionaries
    void engine_init();
    
    /// Process a keyboard key event
    /// @param key_ascii: ASCII value of the key (0-127)
    /// @param is_release: 0 for key press, non-0 for key release
    /// @return: 1 if key was intercepted, 0 otherwise
    int engine_process_key(unsigned int key_ascii, int is_release);
    
    /// Get current pre-edit text (uncommitted pinyin)
    /// @return: pointer to null-terminated string, or NULL if empty
    /// @note: Caller must free with engine_free_string()
    char* engine_get_preedit();
    
    /// Get number of candidates
    /// @return: number of available candidates
    int engine_get_candidate_count();
    
    /// Get candidate at specified index
    /// @param index: zero-based index
    /// @return: pointer to null-terminated string, or NULL if out of bounds
    /// @note: Caller must free with engine_free_string()
    char* engine_get_candidate(int index);
    
    /// Select candidate and commit
    /// @param index: zero-based index
    /// @return: pointer to committed text, or NULL if failed
    /// @note: Caller must free with engine_free_string()
    char* engine_select_candidate(int index);
    
    /// Process backspace
    /// @return: 1 if processed, 0 otherwise
    int engine_backspace();
    
    /// Reset engine state
    void engine_reset();
    
    /// Free string allocated by the engine
    /// @param ptr: pointer returned by engine_get_preedit(), engine_get_candidate(), or engine_select_candidate()
    void engine_free_string(char* ptr);
}

namespace fcitx {

class SmartPinyinEngine : public InputMethodEngine {
public:
    SmartPinyinEngine(Instance* instance);
    ~SmartPinyinEngine() override;

    void activate(const InputMethodEntry& entry) override;
    void deactivate(const InputMethodEntry& entry) override;
    void keyEvent(const KeyEvent& keyEvent) override;
    void reset(const InputMethodEntry& entry) override;

private:
    void updateUI();
    void commitString(int index);

    Instance* instance_;
    std::vector<std::string> candidates_;
    std::string preedit_;
    bool composing_;
};

} // namespace fcitx

#endif // SMART_PINYIN_H
