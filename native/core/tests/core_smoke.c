#include "excodes/core.h"
#include <assert.h>
int main(void) {
    excodes_core *core = excodes_core_create();
    assert(core != 0);
    assert(excodes_core_module_count(core) == 0u);
    assert(excodes_core_load_module(core, 0) == EXCODES_INVALID_ARGUMENT);
    assert(excodes_core_unload_module(core, "missing") == EXCODES_NOT_FOUND);
    assert(excodes_core_module_at(core, 0u) == 0);
    excodes_core_destroy(core);
    return 0;
}
