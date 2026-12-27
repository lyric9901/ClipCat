# AI Video Editor Prompt Guide (ClipCat MCP)

Use this guide to instruct an AI agent (Antigravity CLI, Claude Code, Codex, Cursor, etc.) connected to `clipcat` MCP to edit videos with high-end pacing, color, audio, motion, and frame-level QA.

> **Write root rule:** By default, MCP writes are restricted to your user home folder (`C:\Users\<user>`). Put projects, exports, and working copies under `C:\Users\<user>\Videos\` unless you explicitly widen `CONCAT_MCP_ROOTS`.

## 1. Standard Agent Editing Loop (Always Include)

Copy this operating rule into prompts or agent instructions:

```text
Use the `clipcat` MCP tools to edit this video. Follow this exact loop:
1. Call `concat_version` first to check mode (`window` or `headless`) and available capabilities.
2. Probe every source file with `media_probe` before creating/editing. Match project resolution & fps to the primary A-roll (or the requested target format, e.g. 1080x1920 @ 30fps for Reels/Shorts, 3840x2160 @ 30/60fps for YouTube 4K).
3. Create (`project_create`) or open (`project_open`) the project under my user home folder, import media (`media_import`), and inspect `timeline_read` for real IDs before every structural edit.
4. Query `effects_list` before referencing any effect, filter, audio filter, or transition ID—never guess package IDs.
5. Group related edits with `edit_apply` `{"op": "batch", "commands": [...]}` so each logical phase is one atomic undoable step (`edit_undo`).
6. After every major visual phase (cuts, titles/captions, color/effects, transitions), call `preview_frame` at key timestamps (hook, cut transitions, title peak, outro) and visually verify framing, readability, safe margins, and absence of clipping/black frames.
7. Call `project_save` before starting export.
8. Export with `export_start` (set codec/crf/preset deliberately), wait with `export_wait` (loop if still running), and verify the finished output file exists and report its exact path, duration, resolution, and fps.
```

## 2. Prompt Templates

### A. Viral Reel / Short (9:16, fast pacing, bold captions)
```text
Edit the raw footage in C:\Users\<user>\Videos\<folder> into a 1080x1920 @ 30fps Short under C:\Users\<user>\Videos\Video Editor\<name>.
- Strong 0–2s hook: trim dead intro, open with the highest-energy clip, add a kinetic scale keyframe (1.0 -> 1.12 ease-out).
- Tight cuts: split and ripple-remove pauses/mistakes (`clips_split` + `clips_remove` with `ripple: true`).
- Framing: use `clip_frame` (`fill`) on horizontal footage so there are no black bars, or `timeline_background` blur when keeping full width.
- Titles/captions: use `captions_add` positioned in the lower-safe zone (`offsetY: 0.28`–`0.35`) with bold Hanken Grotesk, high contrast, and highlight hook keywords via `title_style_words`.
- Pacing polish: apply subtle speed ramps (`edit_apply` `setClipSpeedCurve`) and transitions from `effects_list` (`kind: "transition"`).
- QA with `preview_frame` at 0.3s, 1.5s, midpoint, and last 0.5s. Save and export H.264 `crf: 18`, `preset: "medium"`.
```

### B. YouTube Talking Head / Tutorial (16:9, pro polish)
```text
Edit <raw-files> into a 1920x1080 @ 30fps (or 60fps) YouTube video project named <name>.
- Sequence A-roll on the main lane (`clips_add_sequence`), keep `timeline_linkage` ON for ripple trims.
- Layer B-roll on an upper lane (`track_add` / `clip_add`) timed to topic changes, with subtle opacity/scale keyframes (`keyframe_set`).
- Add lower-third titles (`title_add`) with clean alignment and short durations (3–4s), plus key word emphasis (`title_style_words`).
- Check `effects_list` for audio cleanup/enhancement filters and subtle cinematic color look (`effect_layer_add` at tuned opacity via `clip_update`).
- Duck background music relative to dialogue (`clip_update` volume + `fadeIn`/`fadeOut` or `keyframe_set` on `volume`).
- Stabilize shaky shots with `clip_stabilize`.
- Inspect frames across A-roll, B-roll, and lower thirds with `preview_frame`. Save and export H.264 `crf: 18`.
```

### C. High-End Motion / Cutout / Callout Edit
```text
In project <path>, elevate clip <clipId> with:
- Subject cutout + outline stroke using `edit_apply` (`setClipCutout`, `addCutoutStroke`).
- A 1.2s freeze-frame callout at <time>s using `edit_apply` (`freezeFrame`) paired with a shape/title highlight (`addShapeClip` + `title_add`).
- Smooth eased transform animation via `keyframe_set` (`ease: [0.22, 1, 0.36, 1]`).
- Verify cutout edge, text contrast, and frame composition with `preview_frame` before saving and exporting.
```

### D. Multi-Variant Batch (16:9 + 9:16 in one project)
```text
Open <path>. Keep the main 16:9 timeline intact, then use `edit_apply` (`addTimeline`, `renameTimeline`, `setTimelineVideo`, `selectTimeline`) to build a 1080x1920 vertical cut variant with reframed clips (`clip_frame` / `clip_transform`) and adjusted caption `offsetY`. Save and export both timelines.
```

## 3. Verified `clipcat.exe` (v0.2.9) Cheat Sheet

- **Always call `effects_list` first** to get exact effect/filter/transition IDs and parameter ranges (128 built-in packages in v0.2.9).
- **Audio + video separation:** `edit_apply` `detachAudio` / `reattachAudio`.
- **Speed curve:** `edit_apply` `setClipSpeedCurve`.
- **Masking:** `clip_mask` (v0.2.9) or `clip_masks` + `mask_key_set` (v0.2.14+).
- **Freeze frame:** `edit_apply` `freezeFrame`.
- **Cutout + stroke:** `edit_apply` `setClipCutout`, `addCutoutStroke`.
- **Enhance / stabilize:** `edit_apply` `setClipEnhanced`, `clip_stabilize`.
- **Color range / fonts:** `edit_apply` `setMediaColorRange`, `addFont`.
- **Multi-edit undo:** `edit_apply` `batch` wraps many ops into one undoable step.
- **Not in v0.2.9 MCP yet:** Whisper auto-transcribe, TTS voice generation, offline silence/beat detection, reversed clip export, and live editing of a project currently open in the GUI window.
