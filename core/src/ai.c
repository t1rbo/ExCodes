#include "excodes/ai.h"

static excodes_ai_assessment result(
    excodes_ai_compatibility compatibility,
    excodes_ai_reason reason)
{
    const excodes_ai_assessment assessment = { compatibility, reason };
    return assessment;
}

excodes_ai_assessment excodes_ai_assess_model(
    const excodes_ai_hardware_profile *hardware,
    const excodes_ai_model_requirements *requirements)
{
    if (hardware == 0 || requirements == 0 ||
        requirements->model_id == 0 || requirements->model_id[0] == '\0' ||
        requirements->minimum_ram_mb == 0 ||
        requirements->disk_required_mb == 0 ||
        hardware->ram_available_mb > hardware->ram_total_mb ||
        hardware->gpu_vram_known > 1U) {
        return result(EXCODES_AI_COMPATIBILITY_INVALID,
                      EXCODES_AI_REASON_INVALID_INPUT);
    }

    if (requirements->required_architecture != EXCODES_AI_ARCH_UNKNOWN &&
        hardware->architecture != requirements->required_architecture) {
        return result(EXCODES_AI_COMPATIBILITY_INCOMPATIBLE,
                      EXCODES_AI_REASON_ARCHITECTURE_MISMATCH);
    }

    if (hardware->disk_available_mb < requirements->disk_required_mb) {
        return result(EXCODES_AI_COMPATIBILITY_INCOMPATIBLE,
                      EXCODES_AI_REASON_INSUFFICIENT_DISK);
    }

    if (hardware->ram_available_mb < requirements->minimum_ram_mb) {
        return result(EXCODES_AI_COMPATIBILITY_INCOMPATIBLE,
                      EXCODES_AI_REASON_INSUFFICIENT_RAM);
    }

    if (requirements->minimum_vram_mb > 0 &&
        hardware->gpu_vram_known &&
        hardware->gpu_vram_available_mb < requirements->minimum_vram_mb) {
        return result(EXCODES_AI_COMPATIBILITY_INCOMPATIBLE,
                      EXCODES_AI_REASON_INSUFFICIENT_VRAM);
    }

    if (requirements->recommended_ram_mb > 0 &&
        hardware->ram_available_mb < requirements->recommended_ram_mb) {
        return result(EXCODES_AI_COMPATIBILITY_LIMITED,
                      EXCODES_AI_REASON_BELOW_RECOMMENDED_RESOURCES);
    }

    if ((requirements->minimum_vram_mb > 0 ||
         requirements->recommended_vram_mb > 0) &&
        !hardware->gpu_vram_known) {
        return result(EXCODES_AI_COMPATIBILITY_LIMITED,
                      EXCODES_AI_REASON_GPU_MEMORY_UNKNOWN);
    }

    if (requirements->recommended_vram_mb > 0 &&
        hardware->gpu_vram_available_mb < requirements->recommended_vram_mb) {
        return result(EXCODES_AI_COMPATIBILITY_LIMITED,
                      EXCODES_AI_REASON_BELOW_RECOMMENDED_RESOURCES);
    }

    return result(EXCODES_AI_COMPATIBILITY_RECOMMENDED,
                  EXCODES_AI_REASON_NONE);
}
