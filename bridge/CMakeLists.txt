cmake_minimum_required(VERSION 3.20)
project(excodes_bridge VERSION 0.1.0 LANGUAGES C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

add_executable(excodes-bridge
    src/main.c
    src/http_server.c
)

target_include_directories(excodes-bridge PRIVATE src)

if(WIN32)
    target_link_libraries(excodes-bridge PRIVATE ws2_32)
endif()

if(MSVC)
    target_compile_options(excodes-bridge PRIVATE /W4)
else()
    target_compile_options(excodes-bridge PRIVATE -Wall -Wextra -Wpedantic)
endif()

install(TARGETS excodes-bridge RUNTIME DESTINATION bin)
