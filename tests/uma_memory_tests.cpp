// TODO 471: the video memory figure of built-in graphics (transformers/native_render/nr_uma.h), with faked adapters.
// No disc or window: compile with C++17 (cl /std:c++17 /EHsc, or g++ -std=c++17) and run the executable; exit 0 = pass.
#include "../transformers/native_render/nr_uma.h"
#include <cstdio>

namespace
{
    int g_failed = 0;
    void expect(const char *what, unsigned long long got, unsigned long long want)
    {
        if (got != want)
        {
            ++g_failed;
            std::printf("FAIL %s: %llu, expected %llu\n", what, got, want);
        }
        else
            std::printf("ok   %s: %llu\n", what, got);
    }

    nr::uma::Adapter adapter(uint64_t dedicated, uint64_t shared, uint64_t budget, uint64_t ram, int uma)
    {
        nr::uma::Adapter a;
        a.dedicatedMB = dedicated;
        a.sharedMB = shared;
        a.localBudgetMB = budget;
        a.ramMB = ram;
        a.uma = uma;
        return a;
    }
}

int main()
{
    using nr::uma::isUma;
    using nr::uma::policyMB;
    // The ThinkCentre's UHD 630: 128 MB carve-out, 16 GB of RAM (8 GB shared), Windows' budget ~7.9 GB.
    const auto uhd630 = adapter(128, 8126, 7900, 16253, 1);
    expect("UHD 630 is built-in", isUma(uhd630), 1);
    expect("UHD 630 16 GB: a quarter of the RAM", policyMB(uhd630), 4063);
    // An 8 GB laptop (the ThinkPad's UHD 620): a quarter of 8 GB.
    expect("UHD 620 8 GB", policyMB(adapter(128, 3990, 3900, 7987, 1)), 1996);
    // A 32 GB PC with an Iris Xe: capped at kUmaCapMB.
    expect("Iris Xe 32 GB: the cap", policyMB(adapter(128, 16300, 16000, 32600, 1)), nr::uma::kUmaCapMB);
    // No budget known: SharedSystemMemory.
    expect("no budget: shared", policyMB(adapter(128, 3000, 0, 0, 1)), 3000);
    // An AMD APU with a 2 GB carve-out and little RAM: never below its own memory.
    expect("APU, carve-out above the share", policyMB(adapter(2048, 3000, 0, 6000, 1)), 2048);
    // Desktop cards: their own memory, as before.
    const auto xtx = adapter(24560, 16300, 23800, 32600, 0);
    expect("RX 7900 XTX not built-in", isUma(xtx), 0);
    expect("RX 7900 XTX: its own memory", policyMB(xtx), 24560);
    expect("RTX 3070 Ti: its own memory", policyMB(adapter(8031, 16300, 7500, 32600, 0)), 8031);
    expect("GTX 1080 unknown arch: its own memory", policyMB(adapter(8079, 16300, 0, 32600, -1)), 8079);
    // A big carve-out that says UMA (an APU set to 4 GB in the BIOS): kept as its own (over kCheckBelowMB).
    expect("APU 4 GB carve-out", isUma(adapter(4096, 8000, 0, 16000, 1)), 0);
    // Not known (no D3D12): a token carve-out beside shared RAM counts as built-in.
    expect("unknown, 128 MB + shared", isUma(adapter(128, 8000, 0, 16000, -1)), 1);
    expect("unknown, 1 GB card", isUma(adapter(1024, 8000, 0, 16000, -1)), 0);
    std::printf(g_failed ? "%d FAILED\n" : "all passed\n", g_failed);
    return g_failed ? 1 : 0;
}
