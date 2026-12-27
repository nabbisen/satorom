use std::collections::BTreeMap;

use super::{STYLESHEET, Stylesheet, fingerprint};

#[test]
fn the_address_of_the_stylesheet_follows_its_content() {
    let stylesheet = Stylesheet::new();
    assert_eq!(stylesheet.path(), format!("/assets/{}", stylesheet.file()));
    let fingerprint = stylesheet
        .file()
        .strip_prefix("site-")
        .and_then(|rest| rest.strip_suffix(".css"))
        .expect("the form of the name");
    assert_eq!(fingerprint.len(), 16);
    assert!(fingerprint.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_eq!(stylesheet, Stylesheet::new());
}

#[test]
fn the_fingerprint_is_the_known_one() {
    // The published test values of FNV-1a, 64 bits.
    assert_eq!(fingerprint(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fingerprint(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fingerprint(b"foobar"), 0x8594_4171_f739_67e8);
    assert_ne!(
        fingerprint(b"a { color: red }"),
        fingerprint(b"a { color: blue }")
    );
}

/// The colours of one theme, by name.
type Theme = BTreeMap<String, [u8; 3]>;

/// Reads the colours that a block of the stylesheet names.
fn theme(block: &str) -> Theme {
    block
        .lines()
        .filter_map(|line| {
            let (name, value) = line.trim().strip_prefix("--")?.split_once(':')?;
            let hex = value.trim().trim_end_matches(';').strip_prefix('#')?;
            let channel = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
            (hex.len() == 6).then_some(())?;
            Some((name.to_owned(), [channel(0)?, channel(2)?, channel(4)?]))
        })
        .collect()
}

/// The light theme and the dark theme of the stylesheet.
fn themes() -> (Theme, Theme) {
    let (light, rest) = STYLESHEET
        .split_once("@media (prefers-color-scheme: dark)")
        .expect("a dark theme");
    let dark = rest.split_once("*,").expect("the end of the themes").0;
    (theme(light), theme(dark))
}

/// The relative luminance of a colour (WCAG 2.2).
fn luminance([red, green, blue]: [u8; 3]) -> f64 {
    let linear = |channel: u8| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
}

/// The contrast ratio of two colours (WCAG 2.2).
fn contrast(one: [u8; 3], other: [u8; 3]) -> f64 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

#[test]
fn the_contrast_formula_gives_the_known_values() {
    assert!((contrast([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 1e-9);
    assert!((contrast([255, 255, 255], [255, 255, 255]) - 1.0).abs() < 1e-9);
    // #767676 on white is the well-known edge of 4.5 to 1.
    let grey = contrast([0x76, 0x76, 0x76], [255, 255, 255]);
    assert!((4.5..4.6).contains(&grey), "{grey}");
}

#[test]
fn both_themes_name_the_same_colours() {
    let (light, dark) = themes();
    assert_eq!(
        light.keys().collect::<Vec<_>>(),
        dark.keys().collect::<Vec<_>>()
    );
    assert_eq!(light.len(), 15);
}

/// Every pair of colours that the stylesheet puts on top of each other, with
/// the contrast that the pair needs: 4.5 to 1 for text (1.4.3) and 3 to 1
/// for the outline of a control or a state (1.4.11). Body text is held to 7
/// to 1 (1.4.6), which costs nothing here.
const PAIRS: [(&str, &str, f64); 18] = [
    ("text", "bg", 7.0),
    ("text", "surface", 7.0),
    ("text", "note", 7.0),
    ("muted", "bg", 4.5),
    ("muted", "surface", 4.5),
    ("link", "bg", 4.5),
    ("link", "surface", 4.5),
    ("link-visited", "bg", 4.5),
    ("link-visited", "surface", 4.5),
    ("on-accent", "accent", 4.5),
    ("accent", "bg", 3.0),
    ("accent", "surface", 3.0),
    ("line", "bg", 3.0),
    ("line", "surface", 3.0),
    ("stale", "bg", 4.5),
    ("stale", "surface", 4.5),
    ("disputed", "bg", 4.5),
    ("disputed", "surface", 4.5),
];

#[test]
fn every_pair_of_colours_has_enough_contrast_in_both_themes() {
    let (light, dark) = themes();
    let mut weak = Vec::new();
    for (name, theme) in [("light", &light), ("dark", &dark)] {
        for (front, back, needed) in PAIRS {
            let ratio = contrast(theme[front], theme[back]);
            if ratio < needed {
                weak.push(format!(
                    "{name}: {front} on {back} is {ratio:.2}, needs {needed}"
                ));
            }
        }
    }
    assert!(weak.is_empty(), "{weak:#?}");
}

#[test]
fn the_focus_ring_stands_out_from_every_background() {
    // The ring has two colours. One of them must stand out (2.4.7, 1.4.11).
    let (light, dark) = themes();
    for (name, theme) in [("light", &light), ("dark", &dark)] {
        for back in ["bg", "surface", "note"] {
            let best = contrast(theme["focus-ink"], theme[back])
                .max(contrast(theme["focus-glow"], theme[back]));
            assert!(best >= 3.0, "{name}: the focus ring on {back} is {best:.2}");
        }
    }
}

#[test]
fn colours_are_written_in_the_themes_only() {
    let (_, rest) = STYLESHEET
        .split_once("@media (prefers-color-scheme: dark)")
        .expect("a dark theme");
    let rules = rest.split_once("*,").expect("the end of the themes").1;
    for (number, line) in rules.lines().enumerate() {
        let colour = line.contains('#') || line.contains("rgb(") || line.contains("hsl(");
        assert!(
            !colour,
            "a colour outside the themes, line {number} of the rules: {line}"
        );
    }
}

#[test]
fn every_colour_that_is_named_is_used_and_every_one_used_is_named() {
    let (light, _) = themes();
    let used: std::collections::BTreeSet<&str> = STYLESHEET
        .split("var(--")
        .skip(1)
        .filter_map(|rest| rest.split(')').next())
        .filter(|name| !name.starts_with("font-"))
        .collect();
    let named: std::collections::BTreeSet<&str> = light.keys().map(String::as_str).collect();
    assert_eq!(used, named);
}

#[test]
fn the_stylesheet_keeps_its_promises() {
    // Nothing is fetched from elsewhere: the policy of the site forbids it.
    assert!(!STYLESHEET.contains("url("));
    assert!(!STYLESHEET.contains("@import"));
    // Nothing moves, so nothing has to be stopped (2.2.2, 2.3.3).
    assert!(!STYLESHEET.contains("animation") && !STYLESHEET.contains("transition"));
    // The outline of the focus is never taken away (2.4.7).
    assert!(!STYLESHEET.contains("outline: none") && !STYLESHEET.contains("outline: 0;"));
    // Text follows the size that the visitor has chosen (1.4.4): only the
    // width of a line or a frame is ever given in pixels.
    for line in STYLESHEET.lines().filter(|line| line.contains("px")) {
        let property = line.trim().split(':').next().unwrap_or_default();
        assert!(property.starts_with("border"), "a size in pixels: {line}");
    }
    // Nothing overrides what a visitor's own stylesheet says.
    assert!(!STYLESHEET.contains("!important"));
}
