#include "excodes/core.h"

#include <assert.h>

int main(void)
{
    const excodes_core_info info = excodes_core_get_info();

    assert(info.name != 0);
    assert(excodes_core_is_initialized() == 0);

    assert(excodes_core_initialize() == EXCODES_STATUS_OK);
    assert(excodes_core_is_initialized() != 0);

    assert(excodes_core_initialize() == EXCODES_STATUS_OK);
    excodes_core_shutdown();
    assert(excodes_core_is_initialized() == 0);

    return 0;
}
