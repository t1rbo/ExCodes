#include "excodes/language.h"

#include <ctype.h>
#include <string.h>

static const excodes_language_info g_languages[] = {
    { EXCODES_LANGUAGE_PYTHON, "Python", "python", ".py" },
    { EXCODES_LANGUAGE_C, "C", "c", ".c" },
    { EXCODES_LANGUAGE_CPP, "C++", "cpp", ".cpp" },
    { EXCODES_LANGUAGE_JAVASCRIPT, "JavaScript", "javascript", ".js" },
    { EXCODES_LANGUAGE_TYPESCRIPT, "TypeScript", "typescript", ".ts" },
    { EXCODES_LANGUAGE_JAVA, "Java", "java", ".java" },
    { EXCODES_LANGUAGE_CSHARP, "C#", "csharp", ".cs" },
    { EXCODES_LANGUAGE_GO, "Go", "go", ".go" },
    { EXCODES_LANGUAGE_RUST, "Rust", "rust", ".rs" }
};

static int extension_equals(const char *left, const char *right)
{
    while (*left != '\0' && *right != '\0') {
        const unsigned char a = (unsigned char)*left;
        const unsigned char b = (unsigned char)*right;
        if (tolower(a) != tolower(b)) {
            return 0;
        }
        ++left;
        ++right;
    }
    return *left == '\0' && *right == '\0';
}

size_t excodes_language_count(void)
{
    return sizeof(g_languages) / sizeof(g_languages[0]);
}

const excodes_language_info *excodes_language_at(size_t index)
{
    if (index >= excodes_language_count()) {
        return NULL;
    }
    return &g_languages[index];
}

const excodes_language_info *excodes_language_get(excodes_language_id id)
{
    size_t i;
    for (i = 0; i < excodes_language_count(); ++i) {
        if (g_languages[i].id == id) {
            return &g_languages[i];
        }
    }
    return NULL;
}

excodes_language_id excodes_language_detect_path(const char *path)
{
    const char *filename;
    const char *dot;
    const char *slash;
    const char *backslash;
    size_t i;

    if (path == NULL || *path == '\0') {
        return EXCODES_LANGUAGE_UNKNOWN;
    }

    slash = strrchr(path, '/');
    backslash = strrchr(path, '\\');
    filename = path;
    if (slash != NULL && slash + 1 > filename) {
        filename = slash + 1;
    }
    if (backslash != NULL && backslash + 1 > filename) {
        filename = backslash + 1;
    }

    dot = strrchr(filename, '.');
    if (dot == NULL || dot == filename || dot[1] == '\0') {
        return EXCODES_LANGUAGE_UNKNOWN;
    }

    for (i = 0; i < excodes_language_count(); ++i) {
        if (extension_equals(dot, g_languages[i].primary_extension)) {
            return g_languages[i].id;
        }
    }
    return EXCODES_LANGUAGE_UNKNOWN;
}
