#ifndef EXCODES_CORE_H
#define EXCODES_CORE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define EXCODES_CORE_VERSION_MAJOR 0
#define EXCODES_CORE_VERSION_MINOR 1
#define EXCODES_CORE_VERSION_PATCH 0

typedef enum excodes_status {
    EXCODES_STATUS_OK = 0,
    EXCODES_STATUS_INVALID_ARGUMENT = 1,
    EXCODES_STATUS_NOT_INITIALIZED = 2
} excodes_status;

typedef struct excodes_core_info {
    uint32_t version_major;
    uint32_t version_minor;
    uint32_t version_patch;
    const char *name;
} excodes_core_info;

/* Initializes process-local Core state. Safe to call once per process. */
excodes_status excodes_core_initialize(void);

/* Releases Core-owned state. Safe to call after successful initialization. */
void excodes_core_shutdown(void);

/* Returns immutable build information; does not allocate memory. */
excodes_core_info excodes_core_get_info(void);

/* Returns non-zero when Core has been initialized. */
int excodes_core_is_initialized(void);

#ifdef __cplusplus
}
#endif

#endif
