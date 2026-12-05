#ifndef EXCODES_AI_H
#define EXCODES_AI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum excodes_ai_architecture {
    EXCODES_AI_ARCH_UNKNOWN = 0,
    EXCODES_AI_ARCH_X86_64 = 1,
    EXCODES_AI_ARCH_ARM64 = 2
} excodes_ai_architecture;

typedef struct excodes_ai_hardware_profile {
    excodes_ai_architecture architecture;
    uint64_t ram_total_mb;
    uint64_t ram_available_mb;
    uint64_t gpu_vram_available_mb;
    uint64_t disk_available_mb;
    /* Zero means GPU memory has not been measured. */
    uint32_t gpu_vram_known;
} excodes_ai_hardware_profile;

typedef enum excodes_ai_probe_status {
    EXCODES_AI_PROBE_OK = 0,
    EXCODES_AI_PROBE_INVALID_ARGUMENT = 1,
    EXCODES_AI_PROBE_SYSTEM_ERROR = 2
} excodes_ai_probe_status;

typedef struct excodes_ai_model_requirements {
    const char *model_id;
    excodes_ai_architecture required_architecture;
    uint64_t minimum_ram_mb;
    uint64_t recommended_ram_mb;
    uint64_t minimum_vram_mb;
    uint64_t recommended_vram_mb;
    uint64_t download_size_mb;
    uint64_t disk_required_mb;
} excodes_ai_model_requirements;

typedef enum excodes_ai_compatibility {
    EXCODES_AI_COMPATIBILITY_INVALID = 0,
    EXCODES_AI_COMPATIBILITY_INCOMPATIBLE = 1,
    EXCODES_AI_COMPATIBILITY_LIMITED = 2,
    EXCODES_AI_COMPATIBILITY_RECOMMENDED = 3
} excodes_ai_compatibility;

typedef enum excodes_ai_reason {
    EXCODES_AI_REASON_NONE = 0,
    EXCODES_AI_REASON_INVALID_INPUT = 1,
    EXCODES_AI_REASON_ARCHITECTURE_MISMATCH = 2,
    EXCODES_AI_REASON_INSUFFICIENT_RAM = 3,
    EXCODES_AI_REASON_INSUFFICIENT_VRAM = 4,
    EXCODES_AI_REASON_INSUFFICIENT_DISK = 5,
    EXCODES_AI_REASON_BELOW_RECOMMENDED_RESOURCES = 6,
    EXCODES_AI_REASON_GPU_MEMORY_UNKNOWN = 7
} excodes_ai_reason;

typedef struct excodes_ai_assessment {
    excodes_ai_compatibility compatibility;
    excodes_ai_reason reason;
} excodes_ai_assessment;

/*
 * Reads host architecture, physical/available RAM and free space on the
 * filesystem containing storage_path. Uses read-only OS APIs.
 * GPU memory is left unknown until a platform GPU adapter is available.
 * storage_path must name an existing directory or file.
 */
excodes_ai_probe_status excodes_ai_probe_hardware(
    const char *storage_path,
    excodes_ai_hardware_profile *out_profile
);

/* Pure assessment only: no probing, network, download, process or inference. */
excodes_ai_assessment excodes_ai_assess_model(
    const excodes_ai_hardware_profile *hardware,
    const excodes_ai_model_requirements *requirements
);

#ifdef __cplusplus
}
#endif

#endif
