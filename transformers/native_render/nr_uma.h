#pragma once
// nr_uma.h - built-in graphics (a UMA adapter: no memory of its own, the PC's RAM shared) and the video memory figure the
// memory policy is made of (TODO 471).
//
// DXGI's DedicatedVideoMemory on built-in graphics is the BIOS's token carve-out (Intel UHD 630: 128 MB, Iris Xe 128 MB, an
// AMD APU 512 MB - 2 GB). The game took that as the card's memory: the ThinkCentre's UHD 630 (16 GB of RAM) got the large
// images capped at 1024 texels and its budget at 384 MB while the game itself used 793 MB of shared memory with ~11 GB free.
// On such an adapter the figure is the memory Windows lets the GPU have (QueryVideoMemoryInfo's LOCAL segment, which on UMA
// IS shared RAM), else SharedSystemMemory - no more than a quarter of the PC's RAM and kUmaCapMB at most. A card with its own
// memory keeps DedicatedVideoMemory, as before.
//
// TF_UMA_TEST=<dedicated MB>,<shared MB>,<local budget MB>,<RAM MB>,<uma 0/1> (tests): the adapter as if it reported those.
// TF_UMA=0: the dedicated figure on every adapter, as before.
#include <algorithm>
#include <atomic>
#include <cstdint>
#include <cstdio>
#include <cstdlib>

#if defined(_WIN32)
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <dxgi1_4.h>
#include <d3d12.h>
#endif

namespace nr::uma
{
    constexpr uint64_t kUmaCapMB = 4096;          // (the most counted for built-in graphics)
    constexpr uint64_t kCheckBelowMB = 3584;      // (a card with more of its own is never asked: desktop cards unchanged)

    struct Adapter
    {
        uint64_t dedicatedMB = 0; // DXGI DedicatedVideoMemory
        uint64_t sharedMB = 0;    // DXGI SharedSystemMemory
        uint64_t localBudgetMB = 0; // QueryVideoMemoryInfo(LOCAL).Budget (0: not known)
        uint64_t ramMB = 0;       // the PC's RAM (0: not known)
        int uma = -1;             // D3D12_FEATURE_ARCHITECTURE.UMA: 1 yes, 0 no, -1 not known
    };

    // Built-in graphics: the driver says UMA; not known, a token carve-out (512 MB or less) beside shared RAM.
    inline bool isUma(const Adapter &a)
    {
        if (a.uma >= 0)
            return a.uma == 1 && a.dedicatedMB < kCheckBelowMB;
        return a.dedicatedMB <= 512u && a.sharedMB >= 1024u;
    }

    // The video memory figure, MB, the memory policy (nr_policy.cpp) and the HD tools' .gpu.json are made of.
    inline uint64_t policyMB(const Adapter &a)
    {
        if (!isUma(a))
            return a.dedicatedMB;
        uint64_t mb = a.localBudgetMB ? a.localBudgetMB : a.sharedMB;
        if (a.ramMB)
            mb = std::min(mb, a.ramMB / 4u);
        mb = std::min(mb, kUmaCapMB);
        return std::max(mb, a.dedicatedMB);
    }

    // Set by whoever read the adapter (nr_d3d.cpp; graphics_driver.cpp): 1 built-in graphics, 0 not, -1 not known yet.
    inline std::atomic<int> &flag()
    {
        static std::atomic<int> f{-1};
        return f;
    }

    inline bool fakeFromEnv(Adapter &a)
    {
        const char *e = std::getenv("TF_UMA_TEST");
        if (!e || !*e)
            return false;
        unsigned long long d = 0, s = 0, b = 0, r = 0;
        int u = -1;
        if (std::sscanf(e, "%llu,%llu,%llu,%llu,%d", &d, &s, &b, &r, &u) < 2)
            return false;
        a.dedicatedMB = d;
        a.sharedMB = s;
        a.localBudgetMB = b;
        a.ramMB = r;
        a.uma = u;
        return true;
    }

    inline bool off()
    {
        const char *e = std::getenv("TF_UMA");
        return e && *e == '0';
    }

#if defined(_WIN32)
    // The adapter's figures (only asked of D3D12 and Windows when its own memory is under kCheckBelowMB).
    inline Adapter read(IDXGIAdapter1 *adapter)
    {
        Adapter a;
        if (fakeFromEnv(a))
            return a;
        DXGI_ADAPTER_DESC1 desc{};
        if (!adapter || FAILED(adapter->GetDesc1(&desc)))
            return a;
        a.dedicatedMB = static_cast<uint64_t>(desc.DedicatedVideoMemory) >> 20;
        a.sharedMB = static_cast<uint64_t>(desc.SharedSystemMemory) >> 20;
        if (a.dedicatedMB >= kCheckBelowMB || off())
        {
            a.uma = 0;
            return a;
        }
        MEMORYSTATUSEX ms{};
        ms.dwLength = sizeof(ms);
        if (GlobalMemoryStatusEx(&ms))
            a.ramMB = static_cast<uint64_t>(ms.ullTotalPhys) >> 20;
        IDXGIAdapter3 *a3 = nullptr;
        if (SUCCEEDED(adapter->QueryInterface(__uuidof(IDXGIAdapter3), reinterpret_cast<void **>(&a3))))
        {
            DXGI_QUERY_VIDEO_MEMORY_INFO info{};
            if (SUCCEEDED(a3->QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &info)))
                a.localBudgetMB = info.Budget >> 20;
            a3->Release();
        }
        // (D3D12 loaded by name: this header is also used where d3d12.lib is not linked)
        if (HMODULE d3d12 = LoadLibraryW(L"d3d12.dll"))
        {
            using Create = HRESULT(WINAPI *)(IUnknown *, D3D_FEATURE_LEVEL, REFIID, void **);
            if (const auto create = reinterpret_cast<Create>(reinterpret_cast<void *>(GetProcAddress(d3d12, "D3D12CreateDevice"))))
            {
                ID3D12Device *device = nullptr;
                if (SUCCEEDED(create(adapter, D3D_FEATURE_LEVEL_11_0, __uuidof(ID3D12Device), reinterpret_cast<void **>(&device))) && device)
                {
                    D3D12_FEATURE_DATA_ARCHITECTURE arch{};
                    if (SUCCEEDED(device->CheckFeatureSupport(D3D12_FEATURE_ARCHITECTURE, &arch, sizeof(arch))))
                        a.uma = arch.UMA ? 1 : 0;
                    device->Release();
                }
            }
            FreeLibrary(d3d12);
        }
        return a;
    }
#endif
}
