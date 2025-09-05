# Magnetic Joe Rust

A Rust-based game demo project based on old Java game "Magnetic Joe".

## Project Structure

- `data/` - Contains game assets such as images, sounds, levels, etc.
- `src/` - Source code for the project.
  - `game/` - Game-specific logic and components.
  - `geometry/` - Simple geometry shapers and positioning utilities.
  - `mtsdf_atlas/` - Parser and helper for multi-channel signed distance field (MTSDF) font atlas.
  - `sprites_atlas/` - Parser and helper for sprites atlas.
  - `text_layout/` - Simple helper for text layouting.
  - `vulkan/` - Vulkan renderer and related utilities.
  - `audio.rs` - Audio player implementation.
  - `registry.rs` - Simple emulator of registry to save players profile
  - `resourses.rs` - Simple emulator of resourses manager to load game assets
