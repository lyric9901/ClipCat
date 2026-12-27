# ClipCat / Concat for AI agents (MCP)

ClipCat ships a built-in [MCP](https://modelcontextprotocol.io) server inside the desktop binary (`clipcat.exe --mcp`). Any MCP client — Antigravity CLI, Claude Code, Claude Desktop, Codex CLI, Cursor, or VS Code — can connect over stdio to create projects, probe/import media, cut, keyframe, apply effects/transitions/masks, render composited preview frames, and export.

For prompt templates and a strict high-end editing workflow, see [AI_VIDEO_EDITOR_GUIDE.md](AI_VIDEO_EDITOR_GUIDE.md).

## Set it up

Point your MCP client at the ClipCat binary with `["--mcp", "auto"]` (`auto` tries the running window first when **Settings > Automation > Scripts and apps** is enabled, then falls back to headless mode).

| System | Binary path |
| --- | --- |
| Windows (local repo build) | `<repo>\clipcat.exe` |
| Windows (installed for user) | `%LOCALAPPDATA%\Programs\ClipCat\clipcat.exe` (or `Concat\concat.exe`) |
| Windows (installed for everyone / `.msi`) | `C:\Program Files\ClipCat\clipcat.exe` (or `Concat\concat.exe`) |
| macOS | `/Applications/ClipCat.app/Contents/MacOS/clipcat` (or `Concat.app/Contents/MacOS/concat`) |
| Linux (`.deb`, `.rpm`, Arch) | `/usr/bin/clipcat` (or `/usr/bin/concat`) |
| Linux (AppImage) | the `.AppImage` file itself |

### Antigravity CLI (`~/.gemini/config/mcp_config.json`)

Add under `mcpServers`:

```json
{
  "mcpServers": {
    "clipcat": {
      "command": "C:\\path\\to\\clipcat.exe",
      "args": ["--mcp", "auto"]
    }
  }
}
```

### Claude Code

```sh
claude mcp add clipcat -- "C:\path\to\clipcat.exe" --mcp auto
```

### Claude Desktop (`claude_desktop_config.json`)

```json
{
  "mcpServers": {
    "clipcat": {
      "command": "C:\\path\\to\\clipcat.exe",
      "args": ["--mcp", "auto"]
    }
  }
}
```

### Codex CLI (`~/.codex/config.toml`)

```toml
[mcp_servers.clipcat]
command = "C:\\path\\to\\clipcat.exe"
args = ["--mcp", "auto"]
```

### Cursor (`~/.cursor/mcp.json`)

```json
{
  "mcpServers": {
    "clipcat": {
      "command": "C:\\path\\to\\clipcat.exe",
      "args": ["--mcp", "auto"]
    }
  }
}
```

### VS Code / GitHub Copilot (`.vscode/mcp.json`)

```json
{
  "servers": {
    "clipcat": {
      "type": "stdio",
      "command": "C:\\path\\to\\clipcat.exe",
      "args": ["--mcp", "auto"]
    }
  }
}
```

On Windows JSON, always double backslashes (`\\`). Restart the MCP client after editing its config.

## How it reaches ClipCat

`clipcat.exe --mcp` supports three modes, reported by `concat_version` (`mcp.mode`):

- **`window`** (`--mcp window`): connects to the open window's JSON-RPC server (**Settings > Automation > Scripts and apps**) using `automation.json` in the app config folder. Safer while editing in the GUI: it shares the window's open-project registry and single export slot.
- **`headless`** (`--mcp headless`): runs the engine directly inside the MCP subprocess with no window needed. Uses project folder locks (`concat.lock`) so a project open in the window is refused.
- **`auto`** (`--mcp auto`, default): uses `window` when reachable, else falls back to `headless`.

To target a remote/custom local socket explicitly, set `CONCAT_API_ADDRESS` (default port `127.0.0.1:7420`, or whatever **Settings > Automation** shows) and `CONCAT_API_TOKEN` in the client's `env`. Source v0.2.14 also accepts `CLIPCAT_API_ADDRESS` and `CLIPCAT_API_TOKEN`.

### Write boundaries (security)

By default, agents can write files (projects, exports, preview PNGs) **only under the user home directory** (`C:\Users\<user>` on Windows). Attempts outside it are refused.

If you explicitly want to allow additional directories, set `CONCAT_MCP_ROOTS` (or `CLIPCAT_MCP_ROOTS` in v0.2.14+) as a `;`-separated list on Windows (`:` on macOS/Linux) in that client's `env` block. Keep it restricted to home unless you specifically want broader write access.

> **Note:** In current builds, the agent edits its own project folders; editing the project currently open on screen ("live mode", upstream issue #337) is not yet implemented.

## Tools

Tool argument schemas are generated directly from `clipcat-api`'s Rust types via `schemars`, so limits, ranges, and refusals match the engine.

Verified counts:
- **Standalone lightweight server `clipcat-mcp.exe` (v0.2.15, stripped release):** **71 tools**, **158+** built-in effects/filters/audio/transitions/generators (zero Slint/Skia GUI overhead). Takes `[auto|window|headless]` directly (no `--mcp` flag). Note: crate source dirs remain `src/crates/concat-*` on `update/v0.2.15` for cleaner upstream syncs; built binary is staged as `clipcat-mcp.exe`.
- **Shipped GUI binary `clipcat.exe` (v0.2.9):** 45 tools, 54 `edit_apply` commands, 128 built-in effects. Takes `["--mcp", "auto|window|headless"]`.

| Area | Tools |
| --- | --- |
| Projects | `project_list`, `project_create`, `project_open`, `project_save`, `project_close`, `project_set_video` |
| Reading | `timeline_read`, `project_get`, `concat_version` |
| Media & analysis | `media_probe`, `media_import`, `media_peaks` (0.2.14+), `media_filmstrip` (PNG contact sheet, 0.2.14+), `audio_analyze` (silence & beat detection, 0.2.14+) |
| Editing | `clip_add`, `clips_add_sequence`, `clip_trim`, `clips_split`, `clips_move`, `clips_move_to_new_lane` (0.2.14+), `clips_remove`, `clip_update`, `clip_transform`, `clip_speed`, `clip_frame`, `clip_freeze` (0.2.14+), `clip_replace` (0.2.14+), `clip_reverse` (0.2.14+), `clip_use_reversed` (0.2.14+), `reverse_cancel` (0.2.14+), `track_add`, `timeline_linkage` |
| Picture | `clip_mask` (0.2.9) / `clip_masks` (0.2.14+), `mask_key_set` (0.2.14+), `clip_stabilize`, `timeline_background` |
| Titles & auto-captions | `title_add`, `shapes_list` (0.2.14+), `title_style_words`, `title_clear_word_styles`, `captions_add`, `captions_transcribe` (0.2.14+), `captions_place` (0.2.14+), `captions_styles` (0.2.14+), `captions_import` (0.2.14+), `captions_list` (0.2.14+), `captions_edit` (0.2.14+), `captions_cancel` (0.2.14+) |
| AI voiceover & models | `models_list` (0.2.14+), `models_download` (0.2.14+), `models_delete` (0.2.14+), `speech_speak` (0.2.14+), `speech_cancel` (0.2.14+) |
| Keyframes and effects | `keyframe_set`, `keyframe_clear`, `effects_list`, `effect_layer_add`, `effect_key_set` |
| Anything else | `edit_apply` (any engine `op`, including atomic `batch`), `edit_undo`, `edit_redo` |
| Templates | `template_list`, `template_instantiate`, `template_save` (0.2.14+) |
| Export & jobs | `export_start`, `export_status`, `export_wait` (polls any running job incl. captions/speech/reverse/download with outputs), `export_cancel` |
| Looking | `preview_frame` (returns composited PNG image or writes file), `project_cover` (0.2.14+), `clips_bounds` (0.2.14+) |

Edits stay in memory until `project_save`. Times are seconds; keyframe `at` is a fraction of the clip (`0` to `1`); sizes and offsets are fractions of the frame.

## High-end ops via `edit_apply` (already in v0.2.9)

Even when no dedicated top-level tool exists yet, `edit_apply` accepts all 54 commands (check `tools/list` schema for exact fields):

- **Atomic multi-step edits:** `batch`
- **Speed ramps & time:** `setClipSpeedCurve`, `freezeFrame`, `setClipSpeed`
- **VFX / AI picture:** `setClipCutout`, `addCutoutStroke`, `setClipStabilize`, `setClipEnhanced`
- **Transitions & shapes:** `addTransitionClip`, `addShapeClip`, `addLayerClip`
- **Timeline / track / clip structure:** `mergeClips`, `consolidateClips`, `replaceClipMedia`, `detachAudio`, `reattachAudio`, `addTrack`, `removeTrack`, `setTrackFlag`, `addTimeline`, `removeTimeline`, `renameTimeline`, `selectTimeline`, `moveTimeline`
- **Cleanup / metadata:** `clearClipKeys`, `clearEffectKeys`, `addFont`, `removeFont`, `updateMediaPath`, `setMediaColorRange`

## Not yet implemented (roadmap)

- Live window editing (`#337`): editing the project currently open in the GUI window while watching (requires GUI-side command bridge and full `clipcat.exe` Slint rebuild)
- `project.document` raw dump tool (use `project_get` or `timeline_read` instead)

## Protocol

MCP over stdio, newline-delimited JSON-RPC 2.0. Serves both handshake-era MCP (`2025-11-25`, `2025-06-18`, `2025-03-26`, `2024-11-05`) and modern `2026-07-28` (`server/discover` and per-request `_meta`). Supports `ping`, `tools/list`, `tools/call`, `notifications/progress` on `export_wait`, and `notifications/cancelled`. Stdout carries only protocol; logs go to stderr.
