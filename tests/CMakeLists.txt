add_executable(excodes_core_test
    core_lifecycle_test.c
)
target_link_libraries(excodes_core_test PRIVATE excodes_core)
add_test(NAME excodes_core_lifecycle COMMAND excodes_core_test)

add_executable(excodes_ai_test
    ai_compatibility_test.c
)
target_link_libraries(excodes_ai_test PRIVATE excodes_core)
add_test(NAME excodes_ai_compatibility COMMAND excodes_ai_test)

add_executable(excodes_ai_hardware_test
    ai_hardware_probe_test.c
)
target_link_libraries(excodes_ai_hardware_test PRIVATE excodes_core)
add_test(NAME excodes_ai_hardware_probe COMMAND excodes_ai_hardware_test)

add_executable(excodes_language_registry_test
    language_registry_test.c
)
target_link_libraries(excodes_language_registry_test PRIVATE excodes_core)
add_test(NAME excodes_language_registry COMMAND excodes_language_registry_test)
