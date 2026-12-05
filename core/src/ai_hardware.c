#include "excodes/ai.h"

#include <string.h>

#define EXCODES_BYTES_PER_MB (1024ULL * 1024ULL)

static uint64_t bytes_to_mb(uint64_t bytes)
{
    return bytes / EXCODES_BYTES_PER_MB;
}

static uint64_t multiply_saturated(uint64_t left, uint64_t right)
{
    if (right != 0 && left > UINT64_MAX / right) {
        return UINT64_MAX;
    }
    return left * right;
}

static excodes_ai_architecture detect_compile_architecture(void)
{
#if defined(_M_X64) || defined(__x86_64__)
    return EXCODES_AI_ARCH_X86_64;
#elif defined(_M_ARM64) || defined(__aarch64__)
    return EXCODES_AI_ARCH_ARM64;
#else
    return EXCODES_AI_ARCH_UNKNOWN;
#endif
}

#ifdef _WIN32

#define WIN32_LEAN_AND_MEAN
#include <windows.h>

static excodes_ai_probe_status probe_platform(
    const char *storage_path,
    excodes_ai_hardware_profile *profile)
{
    MEMORYSTATUSEX memory;
    SYSTEM_INFO system_info;
    ULARGE_INTEGER available_bytes;
    wchar_t wide_path[32768];
    int wide_length;

    wide_length = MultiByteToWideChar(
        CP_UTF8, MB_ERR_INVALID_CHARS, storage_path, -1,
        wide_path, (int)(sizeof(wide_path) / sizeof(wide_path[0])));
    if (wide_length <= 0) {
        return EXCODES_AI_PROBE_INVALID_ARGUMENT;
    }

    memset(&memory, 0, sizeof(memory));
    memory.dwLength = sizeof(memory);
    if (!GlobalMemoryStatusEx(&memory)) {
        return EXCODES_AI_PROBE_SYSTEM_ERROR;
    }

    GetNativeSystemInfo(&system_info);
    if (system_info.wProcessorArchitecture == PROCESSOR_ARCHITECTURE_AMD64) {
        profile->architecture = EXCODES_AI_ARCH_X86_64;
    } else if (system_info.wProcessorArchitecture == PROCESSOR_ARCHITECTURE_ARM64) {
        profile->architecture = EXCODES_AI_ARCH_ARM64;
    } else {
        profile->architecture = EXCODES_AI_ARCH_UNKNOWN;
    }

    if (!GetDiskFreeSpaceExW(wide_path, &available_bytes, NULL, NULL)) {
        return EXCODES_AI_PROBE_SYSTEM_ERROR;
    }

    profile->ram_total_mb = bytes_to_mb((uint64_t)memory.ullTotalPhys);
    profile->ram_available_mb = bytes_to_mb((uint64_t)memory.ullAvailPhys);
    profile->disk_available_mb = bytes_to_mb((uint64_t)available_bytes.QuadPart);
    return EXCODES_AI_PROBE_OK;
}

#elif defined(__APPLE__)

#include <mach/mach.h>
#include <mach/mach_host.h>
#include <mach/vm_statistics.h>
#include <sys/statvfs.h>
#include <sys/sysctl.h>

static excodes_ai_probe_status probe_platform(
    const char *storage_path,
    excodes_ai_hardware_profile *profile)
{
    uint64_t total_memory_bytes = 0;
    size_t total_memory_size = sizeof(total_memory_bytes);
    vm_size_t page_size = 0;
    vm_statistics64_data_t vm_stats;
    mach_msg_type_number_t count = HOST_VM_INFO64_COUNT;
    struct statvfs disk;
    uint64_t available_pages;

    if (sysctlbyname("hw.memsize", &total_memory_bytes,
                     &total_memory_size, NULL, 0) != 0 ||
        total_memory_bytes == 0) {
        return EXCODES_AI_PROBE_SYSTEM_ERROR;
    }

    if (host_page_size(mach_host_self(), &page_size) != KERN_SUCCESS ||
        page_size == 0) {
        return EXCODES_AI_PROBE_SYSTEM_ERROR;
    }

    if (host_statistics64(mach_host_self(), HOST_VM_INFO64,
                          (host_info64_t)&vm_stats, &count) != KERN_SUCCESS) {
        return EXCODES_AI_PROBE_SYSTEM_ERROR;
    }

    if (statvfs(storage_path, &disk) != 0) {
        return EXCODES_AI_PROBE_SYSTEM_ERROR;
    }

    available_pages = (uint64_t)vm_stats.free_count +
                      (uint64_t)vm_stats.inactive_count +
                      (uint64_t)vm_stats.speculative_count;

    profile->architecture = detect_compile_architecture();
    profile->ram_total_mb = bytes_to_mb(total_memory_bytes);
    profile->ram_available_mb = bytes_to_mb(
        multiply_saturated(available_pages, (uint64_t)page_size));
    profile->disk_available_mb = bytes_to_mb(multiply_saturated(
        (uint64_t)disk.f_bavail, (uint64_t)disk.f_frsize));
    return EXCODES_AI_PROBE_OK;
}

#else

#include <sys/statvfs.h>
#include <unistd.h>

static excodes_ai_probe_status probe_platform(
    const char *storage_path,
    excodes_ai_hardware_profile *profile)
{
    const long page_size = sysconf(_SC_PAGESIZE);
    const long total_pages = sysconf(_SC_PHYS_PAGES);
    const long available_pages = sysconf(_SC_AVPHYS_PAGES);
    struct statvfs disk;

    if (page_size <= 0 || total_pages <= 0 || available_pages < 0) {
        return EXCODES_AI_PROBE_SYSTEM_ERROR;
    }

    if (statvfs(storage_path, &disk) != 0) {
        return EXCODES_AI_PROBE_SYSTEM_ERROR;
    }

    profile->architecture = detect_compile_architecture();
    profile->ram_total_mb = bytes_to_mb(multiply_saturated(
        (uint64_t)total_pages, (uint64_t)page_size));
    profile->ram_available_mb = bytes_to_mb(multiply_saturated(
        (uint64_t)available_pages, (uint64_t)page_size));
    profile->disk_available_mb = bytes_to_mb(multiply_saturated(
        (uint64_t)disk.f_bavail, (uint64_t)disk.f_frsize));
    return EXCODES_AI_PROBE_OK;
}

#endif

excodes_ai_probe_status excodes_ai_probe_hardware(
    const char *storage_path,
    excodes_ai_hardware_profile *out_profile)
{
    excodes_ai_probe_status status;

    if (storage_path == NULL || storage_path[0] == '\0' ||
        out_profile == NULL) {
        return EXCODES_AI_PROBE_INVALID_ARGUMENT;
    }

    memset(out_profile, 0, sizeof(*out_profile));
    out_profile->architecture = detect_compile_architecture();

    status = probe_platform(storage_path, out_profile);
    if (status != EXCODES_AI_PROBE_OK) {
        memset(out_profile, 0, sizeof(*out_profile));
        return status;
    }

    /* No GPU adapter is queried here; zero is explicitly "unknown". */
    out_profile->gpu_vram_known = 0U;
    out_profile->gpu_vram_available_mb = 0U;
    return EXCODES_AI_PROBE_OK;
}
