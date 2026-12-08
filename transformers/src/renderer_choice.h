#pragma once
// (TODO 474) The software renderer is no longer a choice: the Renderer row's Emulated (TF_RENDERER=emulated) and the
// Debug page's Software (PS2X_GPU=0) are gone from F1, and a settings.ini (or a variable) still set to either falls back
// at the start - the native renderer, the emulated GS on the graphics card for the menus and movies - with a line in the
// log. A build with no native renderer keeps the emulated one (it is all it has). TF_ALLOW_EMULATED=1 (developer tests,
// docs/DEBUGGING.md): both still honoured.
namespace renderer_choice
{
    // In main, after settings.ini is read and before anything reads TF_RENDERER or PS2X_GPU.
    void applyFallback();
    // Once the settings rows are registered (the F1 menu's first frame): a fallen-back value written back to settings.ini.
    void persist();
}
