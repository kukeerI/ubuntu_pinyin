#include "smart_pinyin.h"
#include <fcitx/instance.h>
#include <fcitx/candidatelist.h>
#include <fcitx/inputcontext.h>
#include <fcitx/text.h>
#include <fcitx/userinterfacemanager.h>
#include <fcitx/inputmethodentry.h>

using namespace fcitx;

SmartPinyinEngine::SmartPinyinEngine(Instance* instance)
    : InputMethodEngine(instance), instance_(instance), engine_(nullptr), composing_(false) {
    engine_ = pinyin_engine_create();
}

SmartPinyinEngine::~SmartPinyinEngine() {
    if (engine_) {
        pinyin_engine_destroy(engine_);
    }
}

void SmartPinyinEngine::activate(const InputMethodEntry&) {
    reset({});
}

void SmartPinyinEngine::deactivate(const InputMethodEntry&) {
    if (composing_) {
        reset({});
    }
}

void SmartPinyinEngine::keyEvent(const KeyEvent& keyEvent) {
    auto inputContext = keyEvent.inputContext();
    const Key& key = keyEvent.key();

    if (key.isModifier()) {
        return;
    }

    if (key.sym() == FcitxKey_BackSpace) {
        if (composing_) {
            pinyin_engine_process_key(engine_, 0, 1);
            updateUI();
            keyEvent.accept();
        }
        return;
    }

    if (key.sym() == FcitxKey_space) {
        if (composing_ && !candidates_.empty()) {
            commitString(candidates_[0]);
            keyEvent.accept();
        }
        return;
    }

    if (key.sym() >= FcitxKey_1 && key.sym() <= FcitxKey_9) {
        if (composing_) {
            int index = key.sym() - FcitxKey_1;
            if (index < static_cast<int>(candidates_.size())) {
                commitString(candidates_[index]);
                keyEvent.accept();
            }
        }
        return;
    }

    if (key.sym() == FcitxKey_Escape) {
        if (composing_) {
            reset({});
            keyEvent.accept();
        }
        return;
    }

    char ch = static_cast<char>(key.sym());
    if ((ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z')) {
        int count = pinyin_engine_process_key(engine_, tolower(ch), 0);
        
        if (count > 0) {
            composing_ = true;
            updateUI();
            keyEvent.accept();
        }
    }
}

void SmartPinyinEngine::reset(const InputMethodEntry&) {
    pinyin_engine_reset(engine_);
    candidates_.clear();
    preedit_.clear();
    composing_ = false;

    auto inputContext = instance_->currentInputContext();
    if (inputContext) {
        inputContext->updatePreedit(Text());
        inputContext->updateCandidateList(nullptr);
    }
}

void SmartPinyinEngine::updateUI() {
    auto inputContext = instance_->currentInputContext();
    if (!inputContext) return;

    candidates_.clear();
    
    char* preedit_str = nullptr;
    int preedit_len = pinyin_engine_get_preedit(engine_, &preedit_str);
    if (preedit_len > 0 && preedit_str) {
        preedit_ = std::string(preedit_str);
        pinyin_engine_free_string(preedit_str);
    } else {
        preedit_ = "";
    }

    for (int i = 0; i < 9; ++i) {
        char* candidate_str = nullptr;
        int len = pinyin_engine_get_candidate(engine_, i, &candidate_str);
        
        if (len > 0 && candidate_str) {
            candidates_.push_back(std::string(candidate_str));
            pinyin_engine_free_string(candidate_str);
        } else {
            break;
        }
    }

    Text preeditText;
    if (!preedit_.empty()) {
        preeditText.append(preedit_, FcitxColor::Highlight);
    }
    inputContext->updatePreedit(preeditText);

    if (!candidates_.empty()) {
        auto candidateList = std::make_unique<SimpleCandidateList>();
        
        for (size_t i = 0; i < candidates_.size(); ++i) {
            candidateList->append(
                CandidateWord(
                    Text(candidates_[i]),
                    i + 1,
                    "",
                    Text()
                )
            );
        }
        
        inputContext->updateCandidateList(std::move(candidateList));
    } else {
        inputContext->updateCandidateList(nullptr);
    }
}

void SmartPinyinEngine::commitString(const std::string& str) {
    auto inputContext = instance_->currentInputContext();
    if (!inputContext) return;

    char* selected = nullptr;
    pinyin_engine_select_candidate(engine_, 0, &selected);
    
    inputContext->commitString(str);
    reset({});

    if (selected) {
        pinyin_engine_free_string(selected);
    }
}

FCITX_ADDON_FACTORY(SmartPinyinEngineFactory) {
    static SmartPinyinEngine* engine = nullptr;
    
    if (name == "smart_pinyin") {
        if (!engine) {
            engine = new SmartPinyinEngine(instance);
        }
        return engine;
    }
    return nullptr;
}
