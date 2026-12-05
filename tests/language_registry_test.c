#include "excodes/language.h"

#include <assert.h>
#include <stddef.h>
#include <string.h>

int main(void)
{
    size_t i;

    assert(excodes_language_count() == 9U);
    assert(excodes_language_at(0U) != NULL);
    assert(excodes_language_at(8U) != NULL);
    assert(excodes_language_at(9U) == NULL);
    assert(excodes_language_get(EXCODES_LANGUAGE_UNKNOWN) == NULL);

    for (i = 0; i < excodes_language_count(); ++i) {
        const excodes_language_info *info = excodes_language_at(i);
        assert(info != NULL);
        assert(info->name != NULL && info->name[0] != '\0');
        assert(info->language_id != NULL && info->language_id[0] != '\0');
        assert(info->primary_extension != NULL);
        assert(excodes_language_get(info->id) == info);
    }

    assert(excodes_language_detect_path("main.py") == EXCODES_LANGUAGE_PYTHON);
    assert(excodes_language_detect_path("src/MAIN.C") == EXCODES_LANGUAGE_C);
    assert(excodes_language_detect_path("C:\\work\\app.CPP") == EXCODES_LANGUAGE_CPP);
    assert(excodes_language_detect_path("index.js") == EXCODES_LANGUAGE_JAVASCRIPT);
    assert(excodes_language_detect_path("types.ts") == EXCODES_LANGUAGE_TYPESCRIPT);
    assert(excodes_language_detect_path("Main.java") == EXCODES_LANGUAGE_JAVA);
    assert(excodes_language_detect_path("Program.cs") == EXCODES_LANGUAGE_CSHARP);
    assert(excodes_language_detect_path("main.go") == EXCODES_LANGUAGE_GO);
    assert(excodes_language_detect_path("src/lib.rs") == EXCODES_LANGUAGE_RUST);

    assert(excodes_language_detect_path(NULL) == EXCODES_LANGUAGE_UNKNOWN);
    assert(excodes_language_detect_path("") == EXCODES_LANGUAGE_UNKNOWN);
    assert(excodes_language_detect_path("README") == EXCODES_LANGUAGE_UNKNOWN);
    assert(excodes_language_detect_path(".gitignore") == EXCODES_LANGUAGE_UNKNOWN);
    assert(excodes_language_detect_path("main.") == EXCODES_LANGUAGE_UNKNOWN);
    assert(excodes_language_detect_path("folder.py/file") == EXCODES_LANGUAGE_UNKNOWN);
    assert(excodes_language_detect_path("file.unknown") == EXCODES_LANGUAGE_UNKNOWN);

    assert(strcmp(excodes_language_get(EXCODES_LANGUAGE_GO)->language_id, "go") == 0);
    return 0;
}
