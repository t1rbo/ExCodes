add_library(excodes_core STATIC
    src/core.cpp
    src/ai.c
    src/ai_hardware.c
    src/language.c
)

target_include_directories(excodes_core
    PUBLIC
        ${CMAKE_CURRENT_SOURCE_DIR}/include
)

target_compile_features(excodes_core PUBLIC c_std_11 cxx_std_20)

if(MSVC)
    target_compile_options(excodes_core PRIVATE /W4)
else()
    target_compile_options(excodes_core PRIVATE -Wall -Wextra -Wpedantic)
endif()
