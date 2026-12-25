# fs-engine-bevy

The 3D and scene engine of the FreeSynergy compositor: it draws a checked scene headless (offscreen, no window) with Bevy and answers the frame as a PNG picture.

It implements the engine draw port `EngineDraw` of `fs-core-compositor-scene`; a second engine (2D, `fs-engine-blinc`) implements the same port, so the contract is proven against two engines. Bevy is foreign code: it is wrapped here and never changed or forked. Licensed under MIT OR Apache-2.0. Written with AI help (Claude Sonnet 5.5).
