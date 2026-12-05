#include "excodes/core.h"

#include <atomic>

namespace {
std::atomic<bool> initialized{false};
constexpr const char* core_name = "ExCodes Core";
}

extern "C" {

excodes_status excodes_core_initialize(void)
{
    initialized.store(true, std::memory_order_release);
    return EXCODES_STATUS_OK;
}

void excodes_core_shutdown(void)
{
    initialized.store(false, std::memory_order_release);
}

excodes_core_info excodes_core_get_info(void)
{
    const excodes_core_info info = {
        EXCODES_CORE_VERSION_MAJOR,
        EXCODES_CORE_VERSION_MINOR,
        EXCODES_CORE_VERSION_PATCH,
        core_name
    };
    return info;
}

int excodes_core_is_initialized(void)
{
    return initialized.load(std::memory_order_acquire) ? 1 : 0;
}

}
