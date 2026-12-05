add_library(excodes_core STATIC
    src/core.c
)

set_target_properties(excodes_core PROPERTIES
    POSITION_INDEPENDENT_CODE ON
)

target_include_directories(excodes_core
    PUBLIC
        ${CMAKE_CURRENT_SOURCE_DIR}/include
)

target_compile_features(excodes_core PUBLIC c_std_11)

if(MSVC)
    target_compile_options(excodes_core PRIVATE /W4)
else()
    target_compile_options(excodes_core PRIVATE -Wall -Wextra -Wpedantic)
endif()

install(TARGETS excodes_core
    ARCHIVE DESTINATION lib
    LIBRARY DESTINATION lib
    RUNTIME DESTINATION bin
)
