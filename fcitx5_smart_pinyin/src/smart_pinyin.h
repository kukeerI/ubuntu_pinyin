#ifndef SMART_PINYIN_H
#define SMART_PINYIN_H

#include <fcitx/inputmethodengine.h>
#include <fcitx/candidatelist.h>
#include <memory>
#include <string>
#include <vector>

extern "C" {
    void* pinyin_engine_create();
    void pinyin_engine_destroy(void* engine);
    void pinyin_engine_reset(void* engine);
    int pinyin_engine_process_key(void* engine, char ch, int is_backspace);
    int pinyin_engine_get_candidate(void* engine, int index, char** out_str);
    int pinyin_engine_select_candidate(void* engine, int index, char** out_str);
    int pinyin_engine_get_preedit(void* engine, char** out_str);
    void pinyin_engine_free_string(char* str);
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
    void commitString(const std::string& str);

    Instance* instance_;
    void* engine_;
    std::vector<std::string> candidates_;
    std::string preedit_;
    bool composing_;
};

} // namespace fcitx

#endif // SMART_PINYIN_H
