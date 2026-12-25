# Changelog

Version = tag.

## Unreleased

- **Added (new repo, first head): `fs-engine-bevy` implements `EngineDraw` headless with Bevy 0.20.1.** `BevyEngine::start(settings, pictures)` creates the graphics adapter (`AdapterChoice`: automatic, software only, or by name; a missing adapter is the typed `EngineUnavailable`, never a panic) and one render thread that owns the Bevy app (no window, no winit, no audio; the update loop is pumped by hand). `draw(target, checked_scene)` maps the scene to a plan (`plan_scene`, pure, no GPU: the contract draw order, the clip of the client tree around the safe zone, `block-unsupported` for a block name the `BlockTable` does not list, `size-unsupported` above the limits), renders it to a texture and answers a PNG `Frame`. Limits are data (`EngineLimits`: tree bounds of the contract, largest frame, largest texture bytes) under code ceilings. The trusted layer comes only from the contract and is drawn last, above every client item. Text, areas and pictures (by name through a `PictureSource`; a placeholder tile while a picture is unknown) are drawn. Input goes through the contract function `route_input`: client gestures and trusted gestures wait in separate queues (`deliver_client`, `deliver_trusted`), the node id always comes from the scene. Written with AI help (Claude Sonnet 5.5).
