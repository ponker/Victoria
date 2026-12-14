<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:5ff83492e3edef3924ebe22f844d2562984be8e4c096ad69c5237aa477cda657 -->

# Victoria integration

Source: [LarpCity/larp](https://github.com/larpcity/larp), commit `cf59e510085c49bc54a7580401f6088de9a69f77` (GPL-3.0-or-later). LARP’s replacement shader sources include translations of game shaders; see `shaders/replace/README.md`. Victoria omits LARP’s local achievement recorder to preserve its offline domain rule.

Victoria’s Launcher and Play scripts both use LARP. The release ZIP includes Windows builds of the launcher and runtime, plus the compiled replacement shaders. Play from a source checkout builds the locked workspace. See the [Victoria readme](../README.md) for setup and save migration.

- **F10:** Victoria’s settings look, backed by LARP’s settings and controls.
- **FPS counter:** Visible by default, with output FPS shown when frame generation is active.
- **F3:** Switch between stats and the FPS counter. **F9:** Cycle between FPS, stats and hidden.
- **Window caption:** Victoria’s name and frame rate.

Mandy’s trainer, settings and shader caches do not carry across. The launcher exposes the profiles for manual paired save and storage migration.


<!-- /coderabbit-ai-generated:v1 -->