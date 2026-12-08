// (TODO 474) The software renderer's choice retired (renderer_choice.h).
#include "renderer_choice.h"

#include "nr_backend.h"
#include "runtime/ps2_settings.h"

#include <cstdio>
#include <cstdlib>
#include <cstring>

namespace renderer_choice
{
    namespace
    {
        bool g_renderer = false; // (TF_RENDERER fell back to native)
        bool g_gpu = false;      // (PS2X_GPU fell back to the graphics card)

        void set(const char *key, const char *value)
        {
#if defined(_WIN32)
            _putenv_s(key, value);
#else
            setenv(key, value, 1);
#endif
        }

        bool developer()
        {
            const char *e = std::getenv("TF_ALLOW_EMULATED");
            return e && *e == '1';
        }
    }

    void applyFallback()
    {
        if (developer())
            return;
        if (nr::nativeBackendChosen())
            if (const char *r = std::getenv("TF_RENDERER"); r && *r && std::strcmp(r, "native") != 0)
            {
                std::fprintf(stderr, "[settings] TF_RENDERER=%s: the software (emulated) renderer is no longer a choice - the native renderer is used\n", r);
                set("TF_RENDERER", "native");
                g_renderer = true;
            }
        if (const char *g = std::getenv("PS2X_GPU"); g && *g == '0')
        {
            std::fprintf(stderr, "[settings] PS2X_GPU=0: the software renderer is no longer a choice - the graphics card draws\n");
            set("PS2X_GPU", "1");
            g_gpu = true;
        }
    }

    void persist()
    {
        static bool done = false;
        if (done)
            return;
        done = true;
        // (noteChanged writes the row's value to settings.ini: the default's line is removed)
        if (g_renderer)
            ps2_settings::noteChanged("TF_RENDERER", "native");
        if (g_gpu)
            ps2_settings::noteChanged("PS2X_GPU", "1");
    }
}
