cmake_minimum_required(VERSION 3.20)
project(ExCodes VERSION 0.2.0 LANGUAGES C CXX)

option(EXCODES_BUILD_TESTS "Build ExCodes Core tests" ON)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_subdirectory(core)

if(EXCODES_BUILD_TESTS)
    enable_testing()
    add_subdirectory(tests)
endif()
