#include "excodes/core.h"

static int g_initialized = 0;

excodes_status excodes_core_initialize(void)
{
    if (g_initialized) {
        return EXCODES_STATUS_OK;
    }

    /* Keep initialization deterministic and allocation-free for the MVP. */
    g_initialized = 1;
    return EXCODES_STATUS_OK;
}

void excodes_core_shutdown(void)
{
    g_initialized = 0;
}

excodes_core_info excodes_core_get_info(void)
{
    const excodes_core_info info = {
        EXCODES_CORE_VERSION_MAJOR,
        EXCODES_CORE_VERSION_MINOR,
        EXCODES_CORE_VERSION_PATCH,
        "ExCodes Core"
    };
    return info;
}

int excodes_core_is_initialized(void)
{
    return g_initialized;
}
