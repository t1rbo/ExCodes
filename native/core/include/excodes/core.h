#ifndef EXCODES_CORE_H
#define EXCODES_CORE_H
#include <stddef.h>
#include <stdint.h>
#ifdef _WIN32
  #ifdef EXCODES_CORE_BUILD
    #define EXCODES_API __declspec(dllexport)
  #else
    #define EXCODES_API __declspec(dllimport)
  #endif
#else
  #define EXCODES_API __attribute__((visibility("default")))
#endif
#ifdef __cplusplus
extern "C" {
#endif
#define EXCODES_CORE_ABI 1u
typedef enum excodes_status {
 EXCODES_OK=0, EXCODES_INVALID_ARGUMENT, EXCODES_NOT_FOUND,
 EXCODES_ALREADY_LOADED, EXCODES_LOAD_FAILED, EXCODES_ABI_MISMATCH,
 EXCODES_OUT_OF_MEMORY, EXCODES_INTERNAL_ERROR
} excodes_status;
typedef struct excodes_core excodes_core;
typedef struct excodes_module_info {
 uint32_t abi_version;
 const char *name;
 const char *version;
 const char *description;
} excodes_module_info;
typedef const excodes_module_info *(*excodes_module_query_fn)(void);
typedef void (*excodes_module_shutdown_fn)(void);
EXCODES_API excodes_core *excodes_core_create(void);
EXCODES_API void excodes_core_destroy(excodes_core *core);
EXCODES_API excodes_status excodes_core_load_module(excodes_core *core,const char *path);
EXCODES_API excodes_status excodes_core_unload_module(excodes_core *core,const char *name);
EXCODES_API size_t excodes_core_module_count(const excodes_core *core);
EXCODES_API const excodes_module_info *excodes_core_module_at(const excodes_core *core,size_t index);
EXCODES_API const char *excodes_status_string(excodes_status status);
#ifdef __cplusplus
}
#endif
#endif
