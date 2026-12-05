#include "excodes/ai.h"

#include <assert.h>

int main(void)
{
    const excodes_ai_hardware_profile hardware = {
        EXCODES_AI_ARCH_X86_64, 16384, 12000, 8192, 50000
    };
    const excodes_ai_model_requirements requirements = {
        "example-code-model", EXCODES_AI_ARCH_X86_64,
        4096, 8192, 4096, 8192, 6000, 10000
    };

    excodes_ai_assessment assessment =
        excodes_ai_assess_model(&hardware, &requirements);
    assert(assessment.compatibility == EXCODES_AI_COMPATIBILITY_RECOMMENDED);
    assert(assessment.reason == EXCODES_AI_REASON_NONE);

    {
        const excodes_ai_hardware_profile constrained = {
            EXCODES_AI_ARCH_X86_64, 8192, 5000, 2048, 50000
        };
        assessment = excodes_ai_assess_model(&constrained, &requirements);
        assert(assessment.compatibility == EXCODES_AI_COMPATIBILITY_INCOMPATIBLE);
        assert(assessment.reason == EXCODES_AI_REASON_INSUFFICIENT_VRAM);
    }

    {
        const excodes_ai_hardware_profile low_memory = {
            EXCODES_AI_ARCH_X86_64, 8192, 3000, 8192, 50000
        };
        assessment = excodes_ai_assess_model(&low_memory, &requirements);
        assert(assessment.compatibility == EXCODES_AI_COMPATIBILITY_INCOMPATIBLE);
        assert(assessment.reason == EXCODES_AI_REASON_INSUFFICIENT_RAM);
    }

    {
        const excodes_ai_hardware_profile wrong_arch = {
            EXCODES_AI_ARCH_ARM64, 16384, 12000, 8192, 50000
        };
        assessment = excodes_ai_assess_model(&wrong_arch, &requirements);
        assert(assessment.compatibility == EXCODES_AI_COMPATIBILITY_INCOMPATIBLE);
        assert(assessment.reason == EXCODES_AI_REASON_ARCHITECTURE_MISMATCH);
    }

    return 0;
}
