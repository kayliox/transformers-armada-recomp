// TODO 182 / 172 / 183: the ragdolls simulated at the console's 1/30 s at any frame rate.
//
// Every ragdoll (the player's, his sidekick's, the Decepticlones' deaths and knock-downs: taRagDoll, from the pool of
// taRagDollManager) is a Verlet particle system, taVerletIntegrator (count +0x00, particles +0x04, 0x50 bytes each:
// the position +0x00, the position a step before +0x10, the force +0x30). Its Update (0x3C9E90, a0 the integrator,
// f12 the frame's time; called by taRagDoll's update 0x3C4800, which then poses the model from the particles) adds
// gravity to the forces, moves each particle by x + (x - x_before) * damping + force * dt^2 (0x3CA430: the damping a
// constant per step), pushes the particles out of the scenery and the other bodies and keeps the bones' lengths
// (0x3CA310), and clears the forces. The velocity is the step's own: a frame of 1/240 s loses as much to damping as
// one of 1/30 s, and a kick's push out of the kicking foot is spread over eight short pushes that each move it a
// little. Measured on the user's state (Megatron, 182): at 30 the kick gave the player's ragdoll root 114 u/s in one
// frame and he flew into the lava; at 60, 120 and 240 it pushed him at ~40 u/s for a few frames and that was gone
// within ~10 ms - he stayed at Megatron's feet and was kicked again. The same frame-length dependence makes ragdolls
// tumble and spin differently (172) and the human-size one bounce (183).
//
// So each integrator is stepped at the console's rhythm: a step once every 1/30 s of the level's frames (a credit of
// 30/R a frame, as 183's velocity hand-over counts), with the time of those frames summed (1/30 s, or less in the
// game's slow motion, as the console's own frame would have). The frames between take no step. For a smooth picture
// at the PC rate the particles shown between steps are the last two steps' blend at the frame's place between them
// (the pose a step behind, as a fixed-step simulation is shown); the simulation's own positions are put back before
// the next step, so the steps themselves are the console's. The forces given between two steps (a hit's push, the
// game's ApplyForce 0x3C4F30) are kept for the next step, as the console gives them to its next frame.
// TF_RAGDOLL_FIXED_STEP=0: a step every frame, as before; TF_RAGDOLL_SMOOTH=0: the steps shown as they are (30 a
// second); TF_RAGDOLL_STEP_LOG=1: each step's ragdoll, its time and its root particle; TF_RAGDOLL_FIRST_STEP=0: a new
// doll's first step takes only its frame's time, as before TODO 368.
#include "ragdoll_step.h"

#include "port.h"
#include "tuning.h" // (TODO 369: the game stopped - photo mode)
#include "ps2_runtime.h"
#include "ps2_runtime_macros.h"
#include "runtime/ps2_memory.h"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <unordered_map>
#include <vector>
#include "game_version.h" // (TF_GA: the code addresses that differ in the PAL release)

namespace ragdoll_step
{
    namespace
    {
        constexpr uint32_t kUpdate = TF_GA(0x003C9E90u);             // taVerletIntegrator::Update(this, dt)
        constexpr uint32_t kParticleSize = 0x50u, kActive = 0x48u; // (+0x48: Update leaves at once when 0)
        constexpr uint32_t kMaxParticles = 256u;
        PS2Runtime::RecompiledFunction g_update = nullptr;
        bool g_on = true, g_smooth = true, g_log = false, g_firstStep = true;

        struct Doll
        {
            uint32_t count = 0u, particles = 0u;
            uint64_t seen = 0u;          // (the VBlank it was last stepped or shown at)
            float credit = 0.0f;         // 30/R a frame; a step at 1
            float time = 0.0f;           // the frames' time since the last step
            bool first = true;           // its first step still to come (a console frame's time: TODO 368)
            bool before = false;         // a step before the last: the blend's start
            bool shown = false;          // the particles hold the blend, `real` the simulation's own positions
            bool kick = false;           // (TODO 906) Cybertron's throw-back set its velocity: the next frame steps at once
            std::vector<float> real, last, shown_; // (x y z a particle: the simulation's, the last step's start, what is shown)
        };
        std::unordered_map<uint32_t, Doll> g_dolls;

        // TODO 906 (Unicron's Cybertron: touch the planet, or him, and the player stays in the ground for good above 30 fps).
        // The Cybertron ragdoll (taTransformerStateRagdoll::DoPostUpdate 0x477700, state 11) throws the falling body back
        // into space once it is inside 12200 units of the planet's centre and moving in: every particle's velocity set
        // to 13000 units/s outwards (taRagDoll::SetJointVelocity 0x3C65F0: previous = position - v x step, from
        // 0x477B88) and the shield's blue hit shown; the frames after, while the root still moves in (the velocity the
        // state hands to the controller, (root now - root before) / dt) and is inside 22000, the throw is taken as over:
        // LaunchTowardsUnicron + recover + PoweredGlide. On the console the next frame's step already moves the body
        // out. Here the doll steps once a console frame and the frames between show the blend of the last two steps, a
        // step behind: after the throw the shown root goes on falling for up to a console frame, the state reads that as
        // "coming back", ends the throw at once still inside the planet's 12300, the actor update sends the player
        // straight back into the Cybertron ragdoll (0x28E260), which falls and is thrown again - for good, in the ground.
        // So a throw-back's velocity takes effect as on the console: (1) the game judged the fall and set `previous`
        // (position - v x step) from the place shown (the blend); the simulation goes on from that place too, not from
        // its own (up to a step further in: from there the throw's first step, only ~13% of it outwards, still ended
        // inside the place shown, which read as "coming back" again); (2) the doll's next update steps at once (a
        // console frame's time) and shows that step as it is (no blend back to where the body was before the throw);
        // the steps after follow on their usual 30 Hz grid from there. Only this call site (return 0x477B90): the other callers (knock-downs, deaths, the piledriver's held
        // doll, TODO 273) are as before. TF_RAGDOLL_KICK=0: as before.
        constexpr uint32_t kSetJointVelocity = TF_GA(0x003C65F0u);   // taRagDoll::SetJointVelocity(this, index, const v&)
        constexpr uint32_t kThrowBackReturn = TF_GA(0x00477B90u);    // its call in the Cybertron throw-back (DoPostUpdate)
        PS2Runtime::RecompiledFunction g_setJointVelocity = nullptr;
        bool g_kick = true;

        uint32_t word(const uint8_t *rdram, uint32_t a)
        {
            uint32_t v = 0u;
            if (a >= 0x00100000u && a < PS2_RAM_SIZE - 4u)
                std::memcpy(&v, rdram + a, sizeof(v));
            return v;
        }
        bool validRange(uint32_t a, uint32_t bytes) { return a >= 0x00100000u && a < PS2_RAM_SIZE && bytes < PS2_RAM_SIZE - a; }

        void readPositions(const uint8_t *rdram, const Doll &d, std::vector<float> &out)
        {
            out.resize(3u * d.count);
            for (uint32_t i = 0; i < d.count; ++i)
                std::memcpy(&out[3u * i], rdram + d.particles + kParticleSize * i, 3u * sizeof(float));
        }
        void writePositions(uint8_t *rdram, const Doll &d, const std::vector<float> &in)
        {
            for (uint32_t i = 0; i < d.count && 3u * i + 2u < in.size(); ++i)
                std::memcpy(rdram + d.particles + kParticleSize * i, &in[3u * i], 3u * sizeof(float));
        }

        // (TF_RAGDOLL_STEP_LOG) a step: the doll, its time, its first two particles and the first one's force
        void logStep(const uint8_t *rdram, PS2Runtime *runtime, uint32_t self, uint32_t count, uint32_t particles, float time)
        {
            float a[3] = {}, b[3] = {}, f[3] = {};
            std::memcpy(a, rdram + particles, sizeof(a));
            std::memcpy(b, rdram + particles + kParticleSize, sizeof(b));
            std::memcpy(f, rdram + particles + 0x30u, sizeof(f));
            std::fprintf(stderr, "[ragdoll step] tick %llu doll %08x (%u) time %.4f p0 %.3f %.3f %.3f p1 %.3f %.3f %.3f force %.2f %.2f %.2f\n",
                         static_cast<unsigned long long>(runtime->eeScheduler().currentVSyncTick()), self, count, time, a[0], a[1], a[2], b[0], b[1],
                         b[2], f[0], f[1], f[2]);
        }

        void update(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime)
        {
            const int rate = tf::port::levelRate();
            const uint32_t self = getRegU32(ctx, 4);
            const uint32_t count = word(rdram, self), particles = word(rdram, self + 4u);
            const bool entry = ctx->pc == kUpdate;
            // (TODO 369) The game stopped (photo mode: its speed 0, tuning.h): no step. The integrator's move is x + (x - x_before)
            // x damping + force x dt^2 - the inertia is per step, not per second - so steps of a stopped game's near-zero time
            // went on moving the doll (without gravity) for as long as photo mode lasted, and its end never came. It stands
            // where it is and goes on from there afterwards (its last-seen tick kept, so it is not taken for a new one).
            if (entry && tuning::speed() <= 0.0f)
            {
                if (auto it = g_dolls.find(self); it != g_dolls.end())
                    it->second.seen = runtime->eeScheduler().currentVSyncTick();
                ctx->pc = getRegU32(ctx, 31);
                return;
            }
            uint8_t active = 0u;
            if (validRange(self, 0x60u))
                active = rdram[self + kActive];
            if (g_log && entry && active != 0u && count >= 2u && count <= kMaxParticles && validRange(particles, kParticleSize * count) &&
                (!g_on || rate <= 30))
                logStep(rdram, runtime, self, count, particles, ctx->f[12]);
            if (!g_on || !entry || rate <= 30 || active == 0u || count == 0u || count > kMaxParticles ||
                !validRange(particles, kParticleSize * count))
            {
                if (entry)
                    g_dolls.erase(self); // (at rest, gone or not ours: a later step starts it afresh)
                g_update(rdram, ctx, runtime);
                return;
            }
            const uint64_t tick = runtime->eeScheduler().currentVSyncTick();
            const float share = 30.0f / static_cast<float>(rate);
            Doll &d = g_dolls[self];
            const uint64_t gap = static_cast<uint64_t>(std::max(2, tf::port::vblankRate() / 7)); // (~4 console frames)
            if (d.count != count || d.particles != particles || tick > d.seen + gap)
            {
                d = Doll{};
                d.count = count;
                d.particles = particles;
                d.credit = 1.0f - share; // (a new ragdoll: its first frame a step at once)
            }
            if (d.shown) // (the simulation's own positions back before it goes on)
            {
                // (Unless the game moved them since. All of them - a teleport: it goes on from there. Some of them - TODO 273,
                // Cyclonus' whirlwind grab holds the player's ragdoll by one particle, set to his hand every frame: those
                // keep where the game put them, the others get the simulation's own back. Before, one moved particle left
                // every particle at the blend - the pose a step behind - so each step's work was thrown away the frame
                // after: the held player stood still in his first pose for the whole spin, at every rate above 30.)
                std::vector<float> now;
                readPositions(rdram, d, now);
                size_t moved = 0u;
                for (uint32_t i = 0; i < d.count && 3u * i + 2u < now.size() && 3u * i + 2u < d.shown_.size() && 3u * i + 2u < d.real.size(); ++i)
                {
                    const size_t k = 3u * i;
                    if (now[k] == d.shown_[k] && now[k + 1u] == d.shown_[k + 1u] && now[k + 2u] == d.shown_[k + 2u])
                        continue;
                    ++moved;
                    for (size_t c = 0; c < 3u; ++c)
                    {
                        d.real[k + c] = now[k + c]; // (the game's own place for it: kept)
                        if (k + c < d.last.size())
                            d.last[k + c] = now[k + c]; // (and shown there, not blended from where it was)
                    }
                }
                if (g_log && moved != 0u) // (TF_RAGDOLL_STEP_LOG: the game moved particles between two steps)
                    std::fprintf(stderr, "[ragdoll step] doll %08x: the game moved %zu of %u particles between steps%s\n", self, moved, d.count,
                                 moved >= d.count ? " (all: taken as a teleport)" : " (kept where it put them)");
                if (moved >= d.count)
                    d.before = false;
                else
                    writePositions(rdram, d, d.real);
                d.shown = false;
            }
            d.seen = tick;
            d.time += ctx->f[12];
            d.credit += share;
            const uint32_t ra = getRegU32(ctx, 31);
            const bool kicked = d.kick; // (TODO 906: a throw-back's velocity: this frame steps, whatever the credit)
            d.kick = false;
            if (d.credit >= 0.999f || kicked)
            {
                d.credit = kicked ? 0.0f : std::max(0.0f, d.credit - 1.0f);
                readPositions(rdram, d, d.last); // (where this step starts: the blend's start from now on)
                d.before = true;
                if (g_log)
                    logStep(rdram, runtime, self, count, particles, d.time);
                // (TODO 368: a doll's first step takes a console frame's time - the frame's time x R/30, 1/30 s or less in
                // slow motion - not the one frame it started in. A hit that knocks a creature down starts its ragdoll and
                // gives it the push in the same frame (the knock-down's CalculateRagDollEffect): forces go in for one
                // step as force x mass x dt^2, so a first step of 1/R s gave the hit 30/R of its speed - at 60 half the
                // flight, at 240 an eighth. Later steps sum the frames' time to a console frame already.)
                if (d.first && g_firstStep)
                {
                    if (g_log)
                        std::fprintf(stderr, "[ragdoll step] doll %08x: first step %.4f s (a console frame) instead of %.4f\n", self,
                                     d.time / share, d.time);
                    d.time /= share;
                }
                if (kicked && !d.first)
                {
                    // (TODO 906) a console frame's time, as the console's next frame after the throw steps it
                    if (g_log)
                        std::fprintf(stderr, "[ragdoll step] doll %08x: thrown back: steps now, %.4f s (a console frame), shown as it stands\n", self,
                                     ctx->f[12] / share);
                    d.time = ctx->f[12] / share;
                }
                d.first = false;
                ctx->f[12] = d.time;
                d.time = 0.0f;
                g_update(rdram, ctx, runtime);
                if (ctx->pc != ra)
                    return; // (stopped part way: shown as it stands)
                if (kicked)
                    readPositions(rdram, d, d.last); // (TODO 906: shown where the step left it, not blended back towards the fall)
            }
            else
                ctx->pc = ra; // (no step this frame)
            if (g_smooth && d.before)
            {
                readPositions(rdram, d, d.real);
                d.shown_.assign(d.real.size(), 0.0f);
                const float t = std::clamp(d.credit, 0.0f, 1.0f);
                for (size_t i = 0; i < d.shown_.size(); ++i)
                    d.shown_[i] = i < d.last.size() ? d.last[i] + (d.real[i] - d.last[i]) * t : d.real[i];
                writePositions(rdram, d, d.shown_);
                d.shown = true;
            }
        }

        // (TODO 906) taRagDoll::SetJointVelocity: from the Cybertron throw-back, the simulation goes on from the place
        // shown (where the game set `previous` from), and the doll's next update steps at once.
        void setJointVelocity(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime)
        {
            const uint32_t ra = getRegU32(ctx, 31), self = getRegU32(ctx, 4), index = getRegU32(ctx, 5);
            g_setJointVelocity(rdram, ctx, runtime);
            if (ra != kThrowBackReturn || ctx->pc != ra || tf::port::levelRate() <= 30)
                return;
            const auto it = g_dolls.find(self);
            if (it == g_dolls.end())
                return; // (not stepped by us: a step every frame, nothing to do)
            Doll &d = it->second;
            const uint32_t p = d.particles + kParticleSize * index;
            if (index >= d.count || !validRange(p, kParticleSize))
                return;
            const size_t k = 3u * index;
            if (d.shown && k + 2u < d.real.size() && k + 2u < d.shown_.size())
                for (size_t c = 0; c < 3u; ++c)
                    d.real[k + c] = d.shown_[k + c]; // (goes on from the place shown, the one the game judged and set `previous` from)
            if (g_log && !d.kick)
                std::fprintf(stderr, "[ragdoll step] tick %llu doll %08x: Cybertron throw-back (velocity set between steps%s)\n",
                             static_cast<unsigned long long>(runtime->eeScheduler().currentVSyncTick()), self,
                             d.shown ? ", the blend shown: the simulation goes on from the place shown" : "");
            d.kick = true;
        }
    }

    // (TODO 906, a tools log: TF_PLANET_LOG=1) One line a frame for each transformer actor in a level with planetary gravity
    // (Cybertron): after its update (taTransformerActor::TransformerUpdate 0x28E260, a0 the actor), its state (+0xF8), its
    // scene node's position (+0x0C -> +0x14 -> +0x30), the distance from the planet's centre (the world's origin), the
    // velocity the controller holds (context +0x7C -> +0x60) and its part along "out", and in a ragdoll state (10, 11) the
    // state's thrown-back (+0xAF) and recovering (+0xAE) flags.
    namespace planetlog
    {
        constexpr uint32_t kActorUpdate = 0x0028E260u;
        PS2Runtime::RecompiledFunction g_previous = nullptr;

        float readFloat(const uint8_t *rdram, uint32_t a)
        {
            float f = 0.0f;
            if (validRange(a, 4u))
                std::memcpy(&f, rdram + a, sizeof(f));
            return f;
        }

        void actorUpdate(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime)
        {
            const uint32_t actor = getRegU32(ctx, 4), ra = getRegU32(ctx, 31);
            g_previous(rdram, ctx, runtime);
            if (ctx->pc != ra || !validRange(actor, 0x200u))
                return;
            const uint32_t context = word(rdram, actor + 0x7Cu);
            if (!validRange(context, 0x220u) || rdram[context + 0x21Bu] == 0u)
                return;
            const uint32_t state = word(rdram, actor + 0xF8u), node = word(rdram, actor + 0x0Cu);
            const uint32_t transform = validRange(node, 0x18u) ? word(rdram, node + 0x14u) : 0u;
            if (!validRange(transform, 0x40u))
                return;
            float pos[3], vel[3];
            for (uint32_t c = 0; c < 3u; ++c)
            {
                pos[c] = readFloat(rdram, transform + 0x30u + 4u * c);
                vel[c] = readFloat(rdram, context + 0x60u + 4u * c);
            }
            const float r = std::sqrt(pos[0] * pos[0] + pos[1] * pos[1] + pos[2] * pos[2]);
            const float out = r > 0.0f ? (vel[0] * pos[0] + vel[1] * pos[1] + vel[2] * pos[2]) / r : 0.0f;
            int thrown = -1, recovering = -1;
            if ((state == 10u || state == 11u) && validRange(actor + 0x80u + 4u * state, 4u))
            {
                const uint32_t st = word(rdram, actor + 0x80u + 4u * state);
                if (validRange(st, 0xB0u))
                    thrown = rdram[st + 0xAFu], recovering = rdram[st + 0xAEu];
            }
            std::fprintf(stderr, "[planet] tick %llu actor %08x state %u r %.1f pos %.1f %.1f %.1f v_out %.1f |v| %.1f thrown %d recovering %d\n",
                         static_cast<unsigned long long>(runtime->eeScheduler().currentVSyncTick()), actor, state, r, pos[0], pos[1], pos[2], out,
                         std::sqrt(vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]), thrown, recovering);
        }
        // taTransformerStateRagdoll::DoPostUpdate (0x477700, a0 the state, a1 the context, f12 dt): what it judges by, the
        // scene node's place and the actor's place at the update's start (+0x180), the dot of their difference with the
        // place (< 0: "moving in"), before the call; the state after.
        constexpr uint32_t kPostUpdate = TF_GA(0x00477700u);
        PS2Runtime::RecompiledFunction g_postUpdate = nullptr;
        void postUpdate(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime)
        {
            const uint32_t self = getRegU32(ctx, 4), context = getRegU32(ctx, 5), ra = getRegU32(ctx, 31);
            const uint32_t actor = word(rdram, context);
            const float dt = ctx->f[12];
            const bool planet = validRange(context, 0x220u) && rdram[context + 0x21Bu] != 0u && validRange(actor, 0x200u) && validRange(self, 0xB0u);
            float node[3] = {}, start[3] = {};
            int thrown = -1;
            if (planet)
            {
                const uint32_t n = word(rdram, actor + 0x0Cu), transform = validRange(n, 0x18u) ? word(rdram, n + 0x14u) : 0u;
                for (uint32_t c = 0; c < 3u; ++c)
                {
                    node[c] = validRange(transform, 0x40u) ? readFloat(rdram, transform + 0x30u + 4u * c) : 0.0f;
                    start[c] = readFloat(rdram, actor + 0x180u + 4u * c);
                }
                thrown = rdram[self + 0xAFu];
            }
            g_postUpdate(rdram, ctx, runtime);
            if (!planet || ctx->pc != ra)
                return;
            const float r = std::sqrt(node[0] * node[0] + node[1] * node[1] + node[2] * node[2]);
            float dot = 0.0f;
            for (uint32_t c = 0; c < 3u; ++c)
                dot += (node[c] - start[c]) * node[c];
            std::fprintf(stderr, "[planet post] tick %llu r %.1f node %.1f %.1f %.1f start %.1f %.1f %.1f in/out %.1f dt %.4f thrown %d -> state %u\n",
                         static_cast<unsigned long long>(runtime->eeScheduler().currentVSyncTick()), r, node[0], node[1], node[2], start[0], start[1],
                         start[2], r > 0.0f ? dot / r : 0.0f, dt, thrown, word(rdram, actor + 0xF8u));
        }
        void install(PS2Runtime &runtime)
        {
            if (const char *v = std::getenv("TF_PLANET_LOG"); v && *v == '1')
            {
                if ((g_previous = runtime.lookupFunction(kActorUpdate)) != nullptr)
                    runtime.registerFunction(kActorUpdate, actorUpdate);
                if ((g_postUpdate = runtime.lookupFunction(kPostUpdate)) != nullptr)
                    runtime.registerFunction(kPostUpdate, postUpdate);
            }
        }
    }

    // (TODO 368, a tools log: TF_RAGDOLL_CALL_LOG=1) The game's pushes into a ragdoll as they come, every frame: ApplyPointImpact
    // 0x3C4F30 (adds to a particle's force), ApplyExplosion 0x3C4D40, SetJointVelocity 0x3C65F0 - the tick, the doll (a0), the
    // other argument registers, the float ones, and three floats at a1 / a2 where they point into memory.
    namespace calllog
    {
        struct Hook
        {
            uint32_t at;
            const char *name;
            PS2Runtime::RecompiledFunction orig;
        };
        Hook g_hooks[3] = {{TF_GA(0x003C4F30u), "ApplyPointImpact", nullptr}, {TF_GA(0x003C4D40u), "ApplyExplosion", nullptr},
                           {TF_GA(0x003C65F0u), "SetJointVelocity", nullptr}};
        template <int I>
        void hook(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime)
        {
            char vec[2][64] = {"-", "-"};
            for (int k = 0; k < 2; ++k)
            {
                const uint32_t p = getRegU32(ctx, 5 + k);
                if (validRange(p, 12u))
                {
                    float v[3];
                    std::memcpy(v, rdram + p, sizeof(v));
                    std::snprintf(vec[k], sizeof(vec[k]), "(%.3f %.3f %.3f)", v[0], v[1], v[2]);
                }
            }
            std::fprintf(stderr, "[ragdoll call] tick %llu %s doll %08x a1 %08x %s a2 %08x %s a3 %08x f12 %.4f f13 %.4f f14 %.4f\n",
                         static_cast<unsigned long long>(runtime->eeScheduler().currentVSyncTick()), g_hooks[I].name, getRegU32(ctx, 4),
                         getRegU32(ctx, 5), vec[0], getRegU32(ctx, 6), vec[1], getRegU32(ctx, 7), ctx->f[12], ctx->f[13], ctx->f[14]);
            const uint32_t doll = getRegU32(ctx, 4), idx = getRegU32(ctx, 5);
            g_hooks[I].orig(rdram, ctx, runtime);
            // (after it: that particle's position, previous position and force, and the doll's stored step +0x44)
            if (validRange(doll, 0x60u) && idx < kMaxParticles)
            {
                const uint32_t parts = word(rdram, doll + 4u), p = parts + kParticleSize * idx;
                if (validRange(p, kParticleSize))
                {
                    float x[3], xp[3], f[3], dt = 0.0f;
                    std::memcpy(x, rdram + p, sizeof(x));
                    std::memcpy(xp, rdram + p + 0x10u, sizeof(xp));
                    std::memcpy(f, rdram + p + 0x30u, sizeof(f));
                    std::memcpy(&dt, rdram + doll + 0x44u, sizeof(dt));
                    std::fprintf(stderr, "[ragdoll call]   after: particle %u x (%.3f %.3f %.3f) before (%.3f %.3f %.3f) force (%.2f %.2f %.2f), the doll's step %.4f\n",
                                 idx, x[0], x[1], x[2], xp[0], xp[1], xp[2], f[0], f[1], f[2], dt);
                }
            }
        }
        void install(PS2Runtime &runtime)
        {
            const PS2Runtime::RecompiledFunction fns[3] = {hook<0>, hook<1>, hook<2>};
            for (int i = 0; i < 3; ++i)
                if ((g_hooks[i].orig = runtime.lookupFunction(g_hooks[i].at)) != nullptr)
                    runtime.registerFunction(g_hooks[i].at, fns[i]);
        }
    }

    void install(PS2Runtime &runtime)
    {
        if (const char *v = std::getenv("TF_RAGDOLL_CALL_LOG"); v && *v == '1')
            calllog::install(runtime);
        if (const char *v = std::getenv("TF_RAGDOLL_FIXED_STEP"); v && *v == '0')
            g_on = false;
        if (const char *v = std::getenv("TF_RAGDOLL_SMOOTH"); v && *v == '0')
            g_smooth = false;
        if (const char *v = std::getenv("TF_RAGDOLL_FIRST_STEP"); v && *v == '0')
            g_firstStep = false;
        g_log = std::getenv("TF_RAGDOLL_STEP_LOG") != nullptr;
        if ((g_on || g_log) && (g_update = runtime.lookupFunction(kUpdate)) != nullptr)
            runtime.registerFunction(kUpdate, update); // (with the step off, the log alone: every frame's step as before)
        else
            g_on = false;
        if (const char *v = std::getenv("TF_RAGDOLL_KICK"); v && *v == '0')
            g_kick = false;
        if (g_on && g_kick && (g_setJointVelocity = runtime.lookupFunction(kSetJointVelocity)) != nullptr)
            runtime.registerFunction(kSetJointVelocity, setJointVelocity); // (TODO 906: after the call log's, which it then calls)
        planetlog::install(runtime);
    }
}
