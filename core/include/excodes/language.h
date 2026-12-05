#ifndef EXCODES_LANGUAGE_H
#define EXCODES_LANGUAGE_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum excodes_language_id {
    EXCODES_LANGUAGE_UNKNOWN = 0,
    EXCODES_LANGUAGE_PYTHON,
    EXCODES_LANGUAGE_C,
    EXCODES_LANGUAGE_CPP,
    EXCODES_LANGUAGE_JAVASCRIPT,
    EXCODES_LANGUAGE_TYPESCRIPT,
    EXCODES_LANGUAGE_JAVA,
    EXCODES_LANGUAGE_CSHARP,
    EXCODES_LANGUAGE_GO,
    EXCODES_LANGUAGE_RUST
} excodes_language_id;

typedef struct excodes_language_info {
    excodes_language_id id;
    const char *name;
    const char *language_id;
    const char *primary_extension;
} excodes_language_info;

/* Number of languages known to the metadata registry. */
size_t excodes_language_count(void);

/* Returns immutable metadata by zero-based registry index, or NULL. */
const excodes_language_info *excodes_language_at(size_t index);

/* Returns immutable metadata for an ID, or NULL for UNKNOWN/invalid IDs. */
const excodes_language_info *excodes_language_get(excodes_language_id id);

/* Detects a language from a file path extension, case-insensitively.
 * Returns UNKNOWN for NULL, extensionless, or unsupported paths.
 * This is filename detection only; it does not parse or execute source code.
 */
excodes_language_id excodes_language_detect_path(const char *path);

#ifdef __cplusplus
}
#endif

#endif
