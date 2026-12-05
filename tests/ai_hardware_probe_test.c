#include "excodes/ai.h"

#include <assert.h>
#include <stddef.h>

int main(void)
{
    excodes_ai_hardware_profile profile;
    excodes_ai_probe_status status;

    status = excodes_ai_probe_hardware(".", &profile);
    assert(status == EXCODES_AI_PROBE_OK);
    assert(profile.ram_total_mb > 0);
    assert(profile.ram_available_mb > 0);
    assert(profile.ram_available_mb <= profile.ram_total_mb);
    assert(profile.disk_available_mb > 0);
    assert(profile.gpu_vram_known == 0U);
    assert(profile.gpu_vram_available_mb == 0);

    status = excodes_ai_probe_hardware(NULL, &profile);
    assert(status == EXCODES_AI_PROBE_INVALID_ARGUMENT);

    status = excodes_ai_probe_hardware("", &profile);
    assert(status == EXCODES_AI_PROBE_INVALID_ARGUMENT);

    status = excodes_ai_probe_hardware(".", NULL);
    assert(status == EXCODES_AI_PROBE_INVALID_ARGUMENT);

    return 0;
}
