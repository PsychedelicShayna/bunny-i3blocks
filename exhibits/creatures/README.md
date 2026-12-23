# Creatures

**Versions:** `rs` only (`anim-preview` Cargo binary)

Not a block, but a terminal preview for the braille mood animations in [`shared/src/rs/anim.rs`](../../shared/src/rs/anim.rs).

Three creatures drawn on a 4-dot-tall braille canvas grow more worried as an urgency number climbs from `0.00` to `1.00`: a moon that reddens and wobbles up to `REEEED`, a bunny that hops faster and thumps its feet before calling `SHAYNAAAA`, and a kitten that paces, jitters with a startled tail, and calls `SHAYNAAAA` too.

Every creature has a `resolved` state for when the danger passes, which gives both the bunny and the kitten a flower. Live mode never calls it, so the emergency starts again for ever.

No status bar block uses the creatures yet (`eva` imports `shared/src/rs/anim.rs` only for `anim::lerp_color`).

## Build and run

```sh
make creatures
./build/rs/creatures           # Static filmstrip across 0.00..1.00 plus resolved
./build/rs/creatures --live    # Live ANSI truecolour animation in place
```
