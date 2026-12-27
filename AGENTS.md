# AGENTS.md — ClipCat Repository Rules

ClipCat (`lyric9901/ClipCat`) is an AGPL-3.0-or-later fork of upstream [jub0t/Concat](https://github.com/jub0t/Concat).

## Upstream Update Policy (Mandatory)

Whenever the user asks to **update** or **upgrade** this app from GitHub:

1. **Always tell the user what is in the new release FIRST.**
   - Fetch the latest release from `https://api.github.com/repos/jub0t/Concat/releases` (and `git fetch upstream` for `https://github.com/jub0t/Concat.git`).
   - Before upgrading or dropping any feature, list the new release version, date, new features, performance improvements, bug fixes, Android changes, and caveats/warnings.
   - Include a clear overlap table comparing the new upstream features against every custom ClipCat feature below.

2. **Snapshot current work before mutating.**
   - Check `git status --short --branch` and existing backup branches.
   - Commit any uncommitted changes onto `backup/pre-v<target>-wip` before switching, rebasing, or merging so zero user work can be lost.
   - Never run destructive resets (`git reset --hard`, `git clean -fd`) on uncommitted user work.

3. **Keep all custom ClipCat features safe unless officially superseded.**
   - Preserve every custom ClipCat feature, identity asset, installer, provenance doc, and MCP enhancement during the upgrade.
   - Only remove or retire a custom feature when upstream ships an **official equivalent** or an **officially better replacement** for the same job.
   - Explicitly report which custom features were **kept**, **merged/updated**, or **retired** (naming the official upstream replacement and file path).

4. **Maintain attribution & provenance.**
   - Keep `AUTHORS`, `THIRD_PARTY_NOTICES.md`, `LICENSE`, `docs/CODE_PROVENANCE.md`, and SPDX headers intact.
   - Re-check `src/crates/clipcat-host/src/dirs.rs` (`app.clipcat.editor`) and `updates.rs` (`lyric9901/ClipCat`) after every upstream sync.

5. **Verify on this machine before claiming done.**
   - Local toolchain: `RUSTUP_HOME=E:\Tools\rust\rustup`, `CARGO_HOME=E:\Tools\rust\cargo`, `RUSTUP_TOOLCHAIN=1.95.0-x86_64-pc-windows-gnu`, `RUSTUP_AUTO_INSTALL=0`, `PATH` includes `E:\Tools\mingw\mingw64\bin`, `FFMPEG_DIR=E:\Tools\ffmpeg\ffmpeg-n8.1.3-9-g29e619e767-win64-lgpl-shared-8.1`, `ORT_LIB_LOCATION=E:\Tools\ort\lib`, `ORT_PREFER_DYNAMIC_LINK=1`, `ORT_SKIP_DOWNLOAD=1`.
   - Note: `clipcat-mcp.exe` (headless) builds cleanly on `windows-gnu`; the desktop GUI (`concat.exe` / `clipcat.exe`) requires prebuilt `skia-bindings` on MSVC (`x86_64-pc-windows-msvc`), Windows symlink privilege (Developer Mode) for a full Skia source build, or GitHub Actions CI.
   - Keep `src/crates/concat-*` crate names on `update/v0.2.15+` so future upstream 3-way merges stay clean; ClipCat identity lives in `dirs.rs` (`app.clipcat.editor`), `updates.rs` (`lyric9901/ClipCat`), `build.rs`, `app.slint`, assets, installers, and copied binaries (`clipcat-mcp.exe`, `clipcat.exe`).

## Custom ClipCat Features Inventory

Update this list whenever features are added, changed, or retired during an upgrade.

- **Identity & Packaging:** `app.clipcat.editor` data dir (migrating from `app.concat.editor`/`org.standalones.concat`), `lyric9901/ClipCat` update URL, `clipcat.ico` / `assets/icons/clipcat*`, `build.rs` ProductName/FileDescription `"ClipCat"`, `app.slint` title/icon, `assets/windows/clipcat.iss` / `clipcat.wxs`, `AUTHORS`, `docs/CODE_PROVENANCE.md`, `docs/MCP.md`, `docs/AI_VIDEO_EDITOR_GUIDE.md`.
- **Standalone MCP Server (`clipcat-mcp.exe`):** 71-tool catalogue (`audio_analyze`, `media_filmstrip`, `media_peaks`, `captions_*`, `speech_*`, `models_*`, `clip_freeze`, `clip_replace`, `clip_reverse`, `clip_use_reversed`, `reverse_cancel`, `clip_masks`, `mask_key_set`, `clips_bounds`, `clips_move_to_new_lane`, `project_cover`, `shapes_list`, `template_save`), `CLIPCAT_API_ADDRESS`/`CLIPCAT_API_TOKEN`/`CLIPCAT_MCP_MODE` env vars (with `CONCAT_*` fallback), `install_effects` (updated for v0.2.15 `Catalogue::install(&Sources)`).
- **Video Scopes:** `concat-core/src/scopes.rs`, `concat-render/src/scopes.rs`, `ui/inspector/scopes.slint` (Histogram, Luma Waveform, RGB Parade, Vectorscope).
- **Audio Mixer & DSP:** `concat-core/src/audio.rs`, `ui/workspace/audio-mixer.slint`, `timeline.rs` audio fade curves (equal-power pan, ITU-R BS.1770-4 K-weighting LUFS, ducking envelopes).
- **Audio Scrub Trajectory:** `concat-core/src/scrub.rs`, `concat-host/src/playback.rs`.
- **J-K-L Shuttle Transport:** `concat-core/src/time.rs` (`1x/2x/4x/8x` forward/reverse).
- **Hold / Constant Keyframe Ease:** `concat-core/src/animate.rs`.
- **Roll / Slip / Slide Trim Tools:** `concat/src/studio/gestures.rs`, `publish.rs`, `keymap.rs`.
- **3-Point Source Monitor Editing:** `source-preview.slint`, `preview-pane.slint`, `seat.slint`, `timeline-pane.slint`, `concat-export/src/flatten.rs` (`clips_range_in`, Mark In/Out, Insert/Overwrite).
- **Workspaces & Title-Bar Undo/Redo:** `concat-doc/src/workspace.rs`, `title-bar.slint`, `editor.slint`, `dock.rs`.
- **Creative Assets, Meme Sounds & Presets:** `concat-doc/src/assets.rs`, `meme_sounds.rs` (MyInstants), `presets.rs`.
- **Dip to Color Transition:** `concat-effects/packages/concat.dip-color/`.
- **Offline Creator AI (`ai_creator.rs`):** **Retired in `v0.2.15`** (archived on `backup/pre-v0.2.15-wip`), superseded by upstream's official Transcript pause/filler removal (`concat-footage/src/transcript.rs`, `pauses.rs`, `fillers.rs`) and Beat This! neural beat detection + Arrange on the beat (`concat-speech/src/beats.rs`, `concat-footage/src/beat_edit.rs`).
