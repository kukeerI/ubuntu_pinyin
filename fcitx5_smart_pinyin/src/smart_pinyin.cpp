#include "smart_pinyin.h"
#include <fcitx/instance.h>
#include <fcitx/candidatelist.h>
#include <fcitx/inputcontext.h>
#include <fcitx/text.h>
#include <fcitx/userinterfacemanager.h>
#include <fcitx/inputmethodentry.h>
#include <cctype>

using namespace fcitx;

SmartPinyinEngine::SmartPinyinEngine(Instance* instance)
    : InputMethodEngine(instance), instance_(instance), composing_(false) {
    // Initialize the global engine singleton
    engine_init();
}

SmartPinyinEngine::~SmartPinyinEngine() {
    // No need to destroy - using global singleton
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
            engine_backspace();
            updateUI();
            keyEvent.accept();
        }
        return;
    }

    if (key.sym() == FcitxKey_space) {
        if (composing_ && !candidates_.empty()) {
            commitString(0);  // 直接传递索引
            keyEvent.accept();
        }
        return;
    }

    if (key.sym() >= FcitxKey_1 && key.sym() <= FcitxKey_9) {
        if (composing_) {
            int index = key.sym() - FcitxKey_1;
            if (index < static_cast<int>(candidates_.size())) {
                commitString(index);  // 直接传递索引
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
        int intercepted = engine_process_key(static_cast<unsigned int>(tolower(ch)), 0);
        
        if (intercepted != 0) {
            composing_ = true;
            updateUI();
            keyEvent.accept();
        }
    }
}

void SmartPinyinEngine::reset(const InputMethodEntry&) {
    engine_reset();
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
    
    // Get preedit text
    char* preedit_str = engine_get_preedit();
    if (preedit_str) {
        preedit_ = std::string(preedit_str);
        engine_free_string(preedit_str);
    } else {
        preedit_ = "";
    }

    // Get candidates
    int count = engine_get_candidate_count();
    for (int i = 0; i < count && i < 9; ++i) {
        char* candidate_str = engine_get_candidate(i);
        if (candidate_str) {
            candidates_.push_back(std::string(candidate_str));
            engine_free_string(candidate_str);
        }
    }

    // Update preedit UI
    Text preeditText;
    if (!preedit_.empty()) {
        preeditText.append(preedit_, FcitxColor::Highlight);
    }
    inputContext->updatePreedit(preeditText);

    // Update candidate list UI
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

void SmartPinyinEngine::commitString(int index) {
    auto inputContext = instance_->currentInputContext();
    if (!inputContext) return;

    // Select candidate by index (commits to user history)
    char* selected = engine_select_candidate(index);
    if (selected) {
        // Commit the selected string to the input context
        inputContext->commitString(std::string(selected));
        engine_free_string(selected);
    } else if (index >= 0 && index < static_cast<int>(candidates_.size())) {
        // Fallback: use cached candidate string if engine call fails
        inputContext->commitString(candidates_[index]);
    }
    
    // Reset state
    reset({});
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
