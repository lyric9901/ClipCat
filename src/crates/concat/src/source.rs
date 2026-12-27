// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! The source preview: a file from the library seen and heard on its own,
//! before it is anywhere near the timeline (#197).
//!
//! A click on a video or a still in the bin shows it on the monitor,
//! paused at its start, with a chip that names it; Play and Space play it,
//! the monitor's timecode moves through it. A click on a sound plays it at
//! once, with a line moving across its card; a second click pauses it.
//! The timeline is not touched: the monitor and the speakers are lent a
//! scratch copy of the project holding the one clip, and given back the
//! moment the person clicks the timeline or the chip's cross.

use std::sync::Arc;

use concat_doc::commands::{self, Command, Edge as TrimEdge, ItemPatch};
use concat_doc::model::{ItemId, LaneId, Media, MediaKind, Model};
use concat_doc::{Document, Origin, Tick};

use crate::doc_view;
use crate::studio::Studio;
use crate::ui::SourcePreview;
use slint::{ComponentHandle, SharedString};

/// The file lent to the monitor and the speakers.
pub struct Source {
    pub media_id: String,
    pub name: String,
    pub kind: MediaKind,
    /// The bin's row for the file, for its card to show the playing line;
    /// -1 for a sound from the Audio page.
    pub row: i32,
    /// The Audio page's card for the file, or empty for one in the bin.
    pub card: String,
    /// The scratch project flattened, as the monitor draws it.
    pub clips: Arc<Vec<concat_export::ExportClip>>,
    pub duration: f64,
    pub time: f64,
    pub playing: bool,
    pub mark_in: Option<f64>,
    pub mark_out: Option<f64>,
    /// Follows the speakers' clock while it plays.
    timer: slint::Timer,
}

/// A document of its own: one timeline in the frame of the one showing in
/// `doc`, `media` in its bin and one clip of it from zero, and how long that
/// clip runs. What the source preview draws and plays; nothing of it
/// reaches the project.
fn scratch(doc: &Model, media: &Media) -> Option<(Document<Model>, f64)> {
    fn run(scratch: &mut Document<Model>, command: Command) -> Option<commands::Applied> {
        let outcome = commands::run(scratch, &command, Origin(0)).ok()?;
        if let Some(commit) = outcome.commit {
            *scratch = commit.into_document();
        }
        Some(outcome.applied)
    }
    let mut scratch: Document<Model> = Document::new();
    run(&mut scratch, Command::AddTimeline)?;
    let sequence = doc_view::showing(&scratch)?;
    if let Some(shown) = doc_view::sequence(doc) {
        run(
            &mut scratch,
            Command::SetTimelineVideo {
                sequence,
                frame: shown.frame.clone(),
            },
        )?;
    }
    let added = run(
        &mut scratch,
        Command::AddMedia {
            media: media.clone(),
        },
    )?;
    let media = added.created?.typed()?;
    let lane = *doc_view::lanes(&scratch).first()?;
    run(
        &mut scratch,
        Command::AddClip {
            media,
            lane,
            start: Tick::ZERO,
            ripple: false,
        },
    )?;
    let duration = doc_view::items(&scratch)
        .first()
        .map_or(0.0, |(_, item)| doc_view::len_s(item));
    Some((scratch, duration))
}

impl Studio {
    /// A card was clicked. A sound plays, or pauses when it is the one
    /// playing; a picture goes on the monitor, paused at its start.
    pub fn preview_media(&mut self, media_id: &str, row: i32) {
        if let Some(source) = self.source.as_ref()
            && source.media_id == media_id
            && source.card.is_empty()
        {
            if source.kind == MediaKind::Audio {
                self.source_toggle();
            }
            return;
        }
        let Some(media) = doc_view::parse(media_id)
            .and_then(|id| doc_view::media(self.committed(), id))
            .cloned()
        else {
            return;
        };
        let Some(project_dir) = self
            .session
            .as_ref()
            .map(|session| std::path::PathBuf::from(session.path()))
        else {
            return;
        };
        let Some((scratch, duration)) = scratch(self.committed(), &media) else {
            return;
        };
        // The timeline stops: the speakers and the monitor are the
        // source's now.
        self.pause();
        if let Some(old) = self.source.take() {
            old.timer.stop();
        }
        let clips = Arc::new(doc_view::flattened(&scratch, Some(&project_dir)));
        self.host
            .playback
            .set_clips(project_dir, crate::studio::audio_specs(&clips));
        self.host.playback.seek(0.0);
        let sound = media.kind == MediaKind::Audio;
        let (mark_in, mark_out) = self
            .source_marks
            .get(media_id)
            .copied()
            .unwrap_or((None, None));
        self.source = Some(Source {
            media_id: media_id.to_owned(),
            name: media.name.clone(),
            kind: media.kind.clone(),
            row,
            card: String::new(),
            clips,
            duration,
            time: 0.0,
            playing: false,
            mark_in,
            mark_out,
            timer: slint::Timer::default(),
        });
        if sound {
            self.source_toggle();
        }
        self.request_preview();
    }

    /// A card on the Audio page was clicked: its sound plays through the
    /// speakers as a sound from the bin does, without being in the bin, or
    /// pauses when it is the one playing. `card` names it for its card's
    /// playing line.
    pub fn preview_file(&mut self, card: &str, name: &str, path: &std::path::Path) {
        if let Some(source) = self.source.as_ref()
            && source.card == card
        {
            self.source_toggle();
            return;
        }
        let Some(project_dir) = self
            .session
            .as_ref()
            .map(|session| std::path::PathBuf::from(session.path()))
        else {
            return;
        };
        let summary = match concat_host::media::probe(&path.to_string_lossy()) {
            Ok(summary) => summary,
            Err(error) => {
                self.notify(&crate::host::probe_error(&error), true);
                return;
            }
        };
        // A document of its own with the file in its bin and the one clip
        // cut from it: the project's bin is not touched.
        let Some((scratch, duration)) = self::scratch(self.committed(), &summary.to_new_media())
        else {
            return;
        };
        self.pause();
        if let Some(old) = self.source.take() {
            old.timer.stop();
        }
        let clips = Arc::new(doc_view::flattened(&scratch, Some(&project_dir)));
        self.host
            .playback
            .set_clips(project_dir, crate::studio::audio_specs(&clips));
        self.host.playback.seek(0.0);
        // No id of the bin: the file is not in it, and the card names it.
        self.source = Some(Source {
            media_id: String::new(),
            name: name.to_owned(),
            kind: MediaKind::Audio,
            row: -1,
            card: card.to_owned(),
            clips,
            duration,
            time: 0.0,
            playing: false,
            mark_in: None,
            mark_out: None,
            timer: slint::Timer::default(),
        });
        self.source_toggle();
        self.request_preview();
    }

    /// Back to the timeline: its picture on the monitor, its sound in the
    /// speakers, the transport where the playhead was.
    pub fn close_source(&mut self) {
        let Some(source) = self.source.take() else {
            return;
        };
        source.timer.stop();
        self.host.playback.pause();
        self.sync_audio();
        self.host.playback.seek(f64::from(self.playhead));
        self.request_preview();
    }

    /// Play or pause the source, from where it stands; from its start
    /// again once it has played to the end.
    pub fn source_toggle(&mut self) {
        let Some(source) = self.source.as_mut() else {
            return;
        };
        if source.playing {
            source.playing = false;
            source.timer.stop();
            self.host.playback.pause();
            return;
        }
        if source.time >= source.duration - 1e-3 {
            source.time = 0.0;
        }
        source.playing = true;
        self.host.playback.play(source.time);
        source.timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(16),
            || {
                crate::host::Shell::with(|shell, app| {
                    let mut studio = shell.studio.borrow_mut();
                    let position = studio.host.playback.position_now();
                    let Some(source) = studio.source.as_mut() else {
                        return;
                    };
                    source.time = position.min(source.duration);
                    let ended = source.time >= source.duration;
                    if ended {
                        source.playing = false;
                        source.timer.stop();
                    }
                    if ended {
                        studio.host.playback.pause();
                    }
                    studio.request_preview();
                    studio.publish_source(&app);
                });
            },
        );
        self.wake_meters();
    }

    /// The monitor's timecode moved through the source.
    pub fn source_seek(&mut self, seconds: f64) {
        let Some(source) = self.source.as_mut() else {
            return;
        };
        let old_time = source.time;
        source.time = seconds.clamp(0.0, source.duration);
        let time = source.time;
        if source.playing {
            self.host.playback.play(time);
        } else if self.prefs.scrub_audio() {
            self.host
                .playback
                .scrub(old_time, time, self.prefs.scrub_volume());
        } else {
            self.host.playback.seek(time);
        }
        self.request_preview();
    }

    /// What the window shows of the source: the chip, the card's line, the
    /// monitor's readout.
    pub fn publish_source(&self, app: &crate::ui::App) {
        let preview = app.global::<SourcePreview>();
        match self.source.as_ref() {
            Some(source) => {
                preview.set_open(true);
                preview.set_name(source.name.as_str().into());
                preview.set_row(source.row);
                preview.set_card(source.card.as_str().into());
                preview.set_time(source.time as f32);
                preview.set_duration(source.duration as f32);
                preview.set_playing(source.playing);
                preview.set_progress(if source.duration > 0.0 {
                    (source.time / source.duration) as f32
                } else {
                    0.0
                });
                preview.set_mark_in(source.mark_in.map(|v| v as f32).unwrap_or(-1.0));
                preview.set_mark_out(source.mark_out.map(|v| v as f32).unwrap_or(-1.0));
                if let Some(media) =
                    doc_view::parse(&source.media_id).and_then(|id| doc_view::media(self.doc(), id))
                {
                    if let Some(size) = media.size.as_ref() {
                        preview.set_resolution(
                            format!("{}x{}", size.width.get(), size.height.get()).into(),
                        );
                    } else {
                        preview.set_resolution(SharedString::new());
                    }
                    if let Some(rate) = media.rate.as_ref() {
                        let fps = f64::from(rate.num()) / f64::from(rate.den()).max(1.0);
                        preview.set_frame_rate(format!("{fps:.2} fps").into());
                    } else {
                        preview.set_frame_rate(SharedString::new());
                    }
                    if let Some(codec) = media
                        .video_codec
                        .as_deref()
                        .or(media.audio_codec.as_deref())
                    {
                        preview.set_codec(codec.into());
                    } else {
                        preview.set_codec(SharedString::new());
                    }
                } else {
                    preview.set_resolution(SharedString::new());
                    preview.set_frame_rate(SharedString::new());
                    preview.set_codec(SharedString::new());
                }
            }
            None => {
                preview.set_open(false);
                preview.set_row(-1);
                preview.set_card(SharedString::new());
                preview.set_playing(false);
                preview.set_mark_in(-1.0);
                preview.set_mark_out(-1.0);
                preview.set_resolution(SharedString::new());
                preview.set_frame_rate(SharedString::new());
                preview.set_codec(SharedString::new());
            }
        }
    }

    /// Sets the source In point to the current source timecode.
    pub fn source_mark_in(&mut self) {
        let Some(source) = self.source.as_mut() else {
            return;
        };
        let t = source.time;
        source.mark_in = Some(t);
        if source.mark_out.is_some_and(|out| out < t) {
            source.mark_out = None;
        }
        let marks = (source.mark_in, source.mark_out);
        if !source.media_id.is_empty() {
            self.source_marks.insert(source.media_id.clone(), marks);
        }
        self.notify(&format!("Source In: {t:.2}s"), false);
    }

    /// Sets the source Out point to the current source timecode.
    pub fn source_mark_out(&mut self) {
        let Some(source) = self.source.as_mut() else {
            return;
        };
        let t = source.time;
        source.mark_out = Some(t);
        if source.mark_in.is_some_and(|mi| mi > t) {
            source.mark_in = None;
        }
        let marks = (source.mark_in, source.mark_out);
        if !source.media_id.is_empty() {
            self.source_marks.insert(source.media_id.clone(), marks);
        }
        self.notify(&format!("Source Out: {t:.2}s"), false);
    }

    /// Clears source In and Out points.
    pub fn source_clear_marks(&mut self) {
        let Some(source) = self.source.as_mut() else {
            return;
        };
        source.mark_in = None;
        source.mark_out = None;
        if !source.media_id.is_empty() {
            self.source_marks.remove(&source.media_id);
        }
        self.notify("Source marks cleared", false);
    }

    /// Returns the active sequence's marked `(in, out)` points in seconds.
    pub fn current_timeline_marks(&self) -> (Option<f64>, Option<f64>) {
        doc_view::showing(self.doc())
            .and_then(|seq| self.timeline_marks.get(&doc_view::text(seq)).copied())
            .unwrap_or((None, None))
    }

    pub fn timeline_mark_in(&mut self) {
        let Some(seq) = doc_view::showing(self.doc()) else {
            return;
        };
        let key = doc_view::text(seq).to_string();
        let at = f64::from(self.playhead);
        let entry = self.timeline_marks.entry(key).or_insert((None, None));
        entry.0 = Some(at);
        if entry.1.is_some_and(|out| out < at) {
            entry.1 = None;
        }
        self.notify(&format!("Timeline In: {at:.2}s"), false);
    }

    pub fn timeline_mark_out(&mut self) {
        let Some(seq) = doc_view::showing(self.doc()) else {
            return;
        };
        let key = doc_view::text(seq).to_string();
        let at = f64::from(self.playhead);
        let entry = self.timeline_marks.entry(key).or_insert((None, None));
        entry.1 = Some(at);
        if entry.0.is_some_and(|mi| mi > at) {
            entry.0 = None;
        }
        self.notify(&format!("Timeline Out: {at:.2}s"), false);
    }

    pub fn timeline_clear_marks(&mut self) {
        let Some(seq) = doc_view::showing(self.doc()) else {
            return;
        };
        let key = doc_view::text(seq).to_string();
        self.timeline_marks.remove(&key);
        self.notify("Timeline marks cleared", false);
    }

    /// Places the active source (or first bin item) into the timeline using 3-point
    /// Insert (`ripple = true`) or Overwrite (`ripple = false`) editing.
    fn three_point_edit(&mut self, ripple: bool) {
        let (media_id_str, mark_in, mark_out, media_len) = if let Some(source) =
            self.source.as_ref()
            && !source.media_id.is_empty()
        {
            (
                source.media_id.clone(),
                source.mark_in,
                source.mark_out,
                source.duration,
            )
        } else if let Some((id, media)) = doc_view::bin(self.committed()).next() {
            let id_str = doc_view::text(id).to_string();
            let marks = self
                .source_marks
                .get(&id_str)
                .copied()
                .unwrap_or((None, None));
            let len = media
                .length
                .map_or(concat_doc::commands::STILL_LEN.as_f64(), |l| l.as_f64());
            (id_str, marks.0, marks.1, len)
        } else {
            self.notify("No media in project bin", true);
            return;
        };
        let Some(media_id) = doc_view::parse(&media_id_str) else {
            return;
        };
        let is_audio =
            doc_view::media(self.committed(), media_id).is_some_and(|m| m.kind == MediaKind::Audio);
        let lane: Option<LaneId> = if is_audio {
            self.target_audio_lane
                .filter(|id| doc_view::lane(self.committed(), *id).is_some())
        } else {
            self.target_video_lane
                .filter(|id| doc_view::lane(self.committed(), *id).is_some())
        }
        .or_else(|| doc_view::picture_lane(self.committed()))
        .or_else(|| doc_view::lanes(self.committed()).first().copied());
        let Some(lane) = lane else {
            self.notify("No target track available", true);
            return;
        };
        let (tl_in_opt, _) = self.current_timeline_marks();
        let start = doc_view::tick(tl_in_opt.unwrap_or(f64::from(self.playhead)));
        let Some(created) = self
            .apply(Command::AddClip {
                media: media_id,
                lane,
                start,
                ripple,
            })
            .and_then(|id| id.typed::<ItemId>())
        else {
            return;
        };
        let s_in = mark_in.unwrap_or(0.0).clamp(0.0, media_len);
        let s_out = mark_out.unwrap_or(media_len).clamp(s_in, media_len);
        let mut trim_cmds = Vec::new();
        if s_in > 0.01 {
            trim_cmds.push(Command::UpdateClip {
                item: created,
                patch: ItemPatch {
                    offset: Some(doc_view::tick(s_in)),
                    ..ItemPatch::default()
                },
            });
        }
        let target_len = s_out - s_in;
        if let Some(placed) = doc_view::item(self.committed(), created) {
            let delta = doc_view::dur(target_len) - placed.len.dur();
            if delta < concat_doc::TickDur::ZERO {
                trim_cmds.push(Command::TrimClip {
                    item: created,
                    edge: TrimEdge::Tail,
                    delta,
                    ripple: false,
                });
            }
        }
        if !trim_cmds.is_empty() {
            self.apply(Command::Batch {
                commands: trim_cmds,
            });
        }
        let verb = if ripple { "Insert" } else { "Overwrite" };
        self.notify(&format!("{verb} edit applied"), false);
        self.request_preview();
    }

    /// 3-Point Insert Edit: ripples target track forward to make room for source.
    pub fn insert_edit(&mut self) {
        self.three_point_edit(true);
    }

    /// 3-Point Overwrite Edit: places source onto target track without rippling.
    pub fn overwrite_edit(&mut self) {
        self.three_point_edit(false);
    }
}
