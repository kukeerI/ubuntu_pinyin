cmake_minimum_required(VERSION 3.10)
project(fcitx5-smart-pinyin VERSION 0.1.0)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Fcitx5Core REQUIRED)
find_package(Fcitx5Config REQUIRED)
find_package(Fcitx5Module REQUIRED)

include(GNUInstallDirs)

add_library(smart_pinyin MODULE
    src/smart_pinyin.cpp
)

target_link_libraries(smart_pinyin
    Fcitx5::Core
    Fcitx5::Config
    ${CMAKE_CURRENT_SOURCE_DIR}/../target/release/libsmart_pinyin_engine.so
)

target_include_directories(smart_pinyin PRIVATE
    ${FCITX5CORE_INCLUDE_DIRS}
    ${CMAKE_CURRENT_SOURCE_DIR}/src
)

set_target_properties(smart_pinyin PROPERTIES
    PREFIX ""
    OUTPUT_NAME "smart_pinyin"
)

install(TARGETS smart_pinyin
    LIBRARY DESTINATION ${FCITX5_ADDON_INSTALL_DIR}
)

install(FILES data/smart_pinyin.conf
    DESTINATION ${FCITX5_CONFIG_INSTALL_DIR}/inputmethod
)

install(FILES data/smart_pinyin-addon.conf
    DESTINATION ${FCITX5_ADDON_INSTALL_DIR}
)
