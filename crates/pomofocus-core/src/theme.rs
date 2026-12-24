//! Built-in and custom colour themes.

use serde::{Deserialize, Serialize};

use crate::Settings;

pub const MAX_CUSTOM: usize = 12;
pub const NAME_MAX: usize = 16;

/// Id, name, background, darker background, accent.
pub const BUILT_IN: [(&str, &str, u32, u32, u32); 5] = [
    ("tomato", "Tomato", 0xa84336, 0x92392f, 0xb84f40),
    ("ocean", "Tide", 0x397782, 0x2d6570, 0x418b94),
    ("forest", "Moss", 0x52745b, 0x3f6049, 0x5d8566),
    ("sand", "Ochre", 0x9c7343, 0x806037, 0xa27b4a),
    ("rose", "Rose", 0xa55068, 0x8c4057, 0xaf536d),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Custom {
    pub id: String,
    pub name: String,
    /// `#rrggbb`
    pub color: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub background: u32,
    pub darker: u32,
    pub accent: u32,
}

pub fn parse_hex(color: &str) -> Option<u32> {
    let digits = color.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(digits, 16).ok())
        .flatten()
}

/// `share` percent of `a`, the rest of `b`.
fn mix(a: u32, b: u32, share: u32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |out, shift| {
        let (x, y) = ((a >> shift) & 0xff, (b >> shift) & 0xff);
        out | (((x * share + y * (100 - share) + 50) / 100) << shift)
    })
}

fn luminance(rgb: u32) -> f64 {
    let channel = |shift: u32| {
        let v = f64::from((rgb >> shift) & 0xff) / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

fn from_custom(c: &Custom) -> Option<Theme> {
    let mut base = parse_hex(&c.color)?;
    // Light colours are darkened so that white text stays readable.
    if luminance(base) > 0.3 {
        base = mix(base, 0x000000, 55);
    }
    Some(Theme {
        id: c.id.clone(),
        name: c.name.clone(),
        background: base,
        darker: mix(base, 0x000000, 82),
        accent: mix(base, 0xffffff, 90),
    })
}

/// Themes to offer: built-ins that are not hidden, then the custom ones. Never empty.
pub fn visible(s: &Settings) -> Vec<Theme> {
    let built_in = |t: &(&str, &str, u32, u32, u32)| Theme {
        id: t.0.into(),
        name: t.1.into(),
        background: t.2,
        darker: t.3,
        accent: t.4,
    };
    let mut list: Vec<Theme> = BUILT_IN
        .iter()
        .filter(|t| !s.hidden_themes.iter().any(|h| h == t.0))
        .map(built_in)
        .collect();
    list.extend(s.custom_themes.iter().filter_map(from_custom));
    if list.is_empty() {
        list.push(built_in(&BUILT_IN[0]));
    }
    list
}

/// The chosen theme, or the first visible one.
pub fn current(s: &Settings) -> Theme {
    let mut list = visible(s);
    let index = list.iter().position(|t| t.id == s.theme).unwrap_or(0);
    list.swap_remove(index)
}

/// Adds and selects a custom theme. False when the limit is reached or the colour is invalid.
pub fn add(s: &mut Settings, color: &str, name: &str, now_ms: i64) -> bool {
    if s.custom_themes.len() >= MAX_CUSTOM || parse_hex(color).is_none() {
        return false;
    }
    let mut name: String = name.trim().chars().take(NAME_MAX).collect();
    if name.is_empty() {
        name = format!("Custom {}", s.custom_themes.len() + 1);
    }
    let id = format!("c{now_ms}");
    s.theme.clone_from(&id);
    s.custom_themes.push(Custom {
        id,
        name,
        color: color.into(),
    });
    true
}

/// Hides a built-in or deletes a custom theme. The last one cannot be removed.
pub fn remove(s: &mut Settings, id: &str) {
    if visible(s).len() <= 1 {
        return;
    }
    if BUILT_IN.iter().any(|t| t.0 == id) {
        s.hidden_themes.push(id.into());
    } else {
        s.custom_themes.retain(|c| c.id != id);
    }
    if s.theme == id {
        s.theme = current(s).id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_colours_follow_the_reference() {
        let mut s = Settings::default();
        assert!(add(&mut s, "#ffffff", "  ", 1));
        let t = current(&s);
        assert_eq!(t.name, "Custom 1");
        assert_eq!(t.background, 0x8c8c8c);
        assert!(!add(&mut s, "red", "x", 2));
        for i in 2..=MAX_CUSTOM as i64 {
            assert!(add(&mut s, "#102030", "x", i));
        }
        assert!(!add(&mut s, "#102030", "x", 99));
    }

    #[test]
    fn the_last_theme_stays() {
        let mut s = Settings::default();
        for t in BUILT_IN {
            remove(&mut s, t.0);
        }
        assert_eq!(visible(&s).len(), 1);
        assert_eq!(current(&s).id, "rose");
        assert_eq!(s.theme, "rose");
    }
}
