// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Motion graphics and animation presets for timeline items.
//!
//! Presets generate real keyframe entries on items, allowing users to
//! visually inspect, customize, retime, or refine them with curve editors.

use crate::model::{Animated, Ease, Item, Key};
use crate::time::Tick;

/// Metadata description of an animation preset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetInfo {
    /// Unique machine identifier for this preset.
    pub id: &'static str,
    /// Human-readable display name.
    pub name: &'static str,
    /// Category grouping (Entrance, Exit, Motion).
    pub category: &'static str,
    /// Detailed description of the motion style.
    pub description: &'static str,
}

/// Built-in motion graphics presets.
pub const PRESETS: &[PresetInfo] = &[
    PresetInfo {
        id: "fade-in",
        name: "Fade In",
        category: "Entrance",
        description: "Smooth fade in from transparent to fully opaque",
    },
    PresetInfo {
        id: "fade-out",
        name: "Fade Out",
        category: "Exit",
        description: "Smooth fade out from opaque to transparent",
    },
    PresetInfo {
        id: "pop-in",
        name: "Pop In",
        category: "Entrance",
        description: "Scale pop with overshoot settling into place",
    },
    PresetInfo {
        id: "slide-in-left",
        name: "Slide In Left",
        category: "Entrance",
        description: "Slide in smoothly from the left edge of frame",
    },
    PresetInfo {
        id: "slide-in-right",
        name: "Slide In Right",
        category: "Entrance",
        description: "Slide in smoothly from the right edge of frame",
    },
    PresetInfo {
        id: "slide-in-top",
        name: "Slide In Top",
        category: "Entrance",
        description: "Slide in smoothly from the top edge of frame",
    },
    PresetInfo {
        id: "slide-in-bottom",
        name: "Slide In Bottom",
        category: "Entrance",
        description: "Slide in smoothly from the bottom edge of frame",
    },
    PresetInfo {
        id: "bounce",
        name: "Bounce",
        category: "Motion",
        description: "Decaying vertical bounce settling on position",
    },
    PresetInfo {
        id: "shake",
        name: "Shake",
        category: "Motion",
        description: "Rapid energetic horizontal camera shake",
    },
    PresetInfo {
        id: "spin-in",
        name: "Spin In",
        category: "Entrance",
        description: "Fast 360-degree rotation and scale zoom entrance",
    },
    PresetInfo {
        id: "zoom-in",
        name: "Zoom In",
        category: "Entrance",
        description: "Smooth zoom into standard framing",
    },
    PresetInfo {
        id: "zoom-out",
        name: "Zoom Out",
        category: "Exit",
        description: "Smooth zoom out to background",
    },
];

const EASE_IN: Ease = Ease::Bezier {
    x1: 0.42,
    y1: 0.0,
    x2: 1.0,
    y2: 1.0,
};
const EASE_OUT: Ease = Ease::Bezier {
    x1: 0.0,
    y1: 0.0,
    x2: 0.58,
    y2: 1.0,
};
const EASE_IN_OUT: Ease = Ease::Bezier {
    x1: 0.42,
    y1: 0.0,
    x2: 0.58,
    y2: 1.0,
};

fn set_key(track: &mut Animated<f64>, len_ticks: i64, frac: f64, value: f64, ease: Ease) {
    let tick = Tick::new((frac.clamp(0.0, 1.0) * len_ticks as f64).round() as i64);
    if let Some(existing) = track.keys.iter_mut().find(|k| k.at == tick) {
        existing.value = value;
        existing.ease = ease;
        return;
    }
    let pos = track.keys.partition_point(|k| k.at < tick);
    track.keys.insert(
        pos,
        Key {
            at: tick,
            value,
            ease,
        },
    );
}

/// Applies an animation preset to an item by setting real keyframes.
/// Returns true if the preset was recognized and applied.
pub fn apply_preset(item: &mut Item, preset: &str) -> bool {
    let len = item.len.get();
    match preset.to_lowercase().as_str() {
        "fade-in" => {
            set_key(&mut item.picture.opacity, len, 0.0, 0.0, EASE_OUT);
            set_key(&mut item.picture.opacity, len, 0.15, 1.0, Ease::LINEAR);
            true
        }
        "fade-out" => {
            set_key(&mut item.picture.opacity, len, 0.85, 1.0, EASE_IN);
            set_key(&mut item.picture.opacity, len, 1.0, 0.0, Ease::LINEAR);
            true
        }
        "pop-in" => {
            set_key(&mut item.picture.scale, len, 0.0, 0.05, EASE_OUT);
            set_key(&mut item.picture.scale, len, 0.12, 1.15, EASE_IN_OUT);
            set_key(&mut item.picture.scale, len, 0.20, 1.0, Ease::LINEAR);
            true
        }
        "slide-in-left" => {
            set_key(&mut item.picture.offset_x, len, 0.0, -1.0, EASE_OUT);
            set_key(&mut item.picture.offset_x, len, 0.20, 0.0, Ease::LINEAR);
            true
        }
        "slide-in-right" => {
            set_key(&mut item.picture.offset_x, len, 0.0, 1.0, EASE_OUT);
            set_key(&mut item.picture.offset_x, len, 0.20, 0.0, Ease::LINEAR);
            true
        }
        "slide-in-top" => {
            set_key(&mut item.picture.offset_y, len, 0.0, -1.0, EASE_OUT);
            set_key(&mut item.picture.offset_y, len, 0.20, 0.0, Ease::LINEAR);
            true
        }
        "slide-in-bottom" => {
            set_key(&mut item.picture.offset_y, len, 0.0, 1.0, EASE_OUT);
            set_key(&mut item.picture.offset_y, len, 0.20, 0.0, Ease::LINEAR);
            true
        }
        "bounce" => {
            set_key(&mut item.picture.offset_y, len, 0.0, 0.0, EASE_OUT);
            set_key(&mut item.picture.offset_y, len, 0.08, -0.20, EASE_IN);
            set_key(&mut item.picture.offset_y, len, 0.16, 0.0, EASE_OUT);
            set_key(&mut item.picture.offset_y, len, 0.22, -0.08, EASE_IN);
            set_key(&mut item.picture.offset_y, len, 0.28, 0.0, Ease::LINEAR);
            true
        }
        "shake" => {
            set_key(&mut item.picture.offset_x, len, 0.0, 0.0, Ease::LINEAR);
            set_key(&mut item.picture.offset_x, len, 0.04, -0.05, Ease::LINEAR);
            set_key(&mut item.picture.offset_x, len, 0.08, 0.05, Ease::LINEAR);
            set_key(&mut item.picture.offset_x, len, 0.12, -0.03, Ease::LINEAR);
            set_key(&mut item.picture.offset_x, len, 0.16, 0.03, Ease::LINEAR);
            set_key(&mut item.picture.offset_x, len, 0.20, 0.0, Ease::LINEAR);
            true
        }
        "spin-in" => {
            set_key(&mut item.picture.rotation, len, 0.0, -360.0, EASE_OUT);
            set_key(&mut item.picture.rotation, len, 0.25, 0.0, Ease::LINEAR);
            set_key(&mut item.picture.scale, len, 0.0, 0.0, EASE_OUT);
            set_key(&mut item.picture.scale, len, 0.25, 1.0, Ease::LINEAR);
            true
        }
        "zoom-in" => {
            set_key(&mut item.picture.scale, len, 0.0, 0.5, EASE_OUT);
            set_key(&mut item.picture.scale, len, 0.20, 1.0, Ease::LINEAR);
            true
        }
        "zoom-out" => {
            set_key(&mut item.picture.scale, len, 0.80, 1.0, EASE_IN);
            set_key(&mut item.picture.scale, len, 1.0, 0.5, Ease::LINEAR);
            true
        }
        _ => false,
    }
}
