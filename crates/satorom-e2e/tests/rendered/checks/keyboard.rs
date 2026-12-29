//! Check 3, keyboard: the skip link comes first and leads past the header,
//! the tab key then reaches every link and control once, in the order of the
//! document, and leaves the last one, and whatever has the focus shows it and
//! can be seen.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::driver::{Browser, Done, ENTER, TAB};

/// The element that has the focus, as it looks, or `null` when the focus is
/// on no element of the page.
const FOCUSED: &str = "
const element = document.activeElement;
if (!element || element === document.body || element === document.documentElement) {
  return null;
}
const style = getComputedStyle(element);
// The background on which the outline is drawn: that of the nearest element
// around this one that has one.
let around = element.parentElement;
let background = null;
while (around && background === null) {
  const color = getComputedStyle(around).backgroundColor;
  background = color === 'rgba(0, 0, 0, 0)' ? null : color;
  around = around.parentElement;
}
const box = element.getBoundingClientRect();
return {
  index: window.__controls.indexOf(element),
  what: window.__describe(element),
  outline: style.outlineStyle,
  width: parseFloat(style.outlineWidth),
  color: style.outlineColor,
  background,
  inside: box.top >= -0.5 && box.left >= -0.5 && box.bottom <= innerHeight + 0.5 &&
    box.right <= document.documentElement.clientWidth + 0.5,
};
";

/// Whether the focus is on the skip link: a link to the main content.
const ON_THE_SKIP_LINK: &str = "
const element = document.activeElement;
const main = document.querySelector('main');
return !!(main && main.id && element && element.tagName === 'A' &&
  element.getAttribute('href') === '#' + main.id);
";

/// After the skip link, the tab key reaches the first control of the main
/// content or after it, and none before it.
const PAST_THE_HEADER: &str = "
const main = document.querySelector('main');
const next = window.__controls.find((control) => main.contains(control) ||
  (main.compareDocumentPosition(control) & Node.DOCUMENT_POSITION_FOLLOWING));
const element = document.activeElement;
return {
  right: next ? element === next : !window.__controls.includes(element),
  got: window.__describe(element),
  expected: window.__describe(next),
};
";

#[derive(Debug, Deserialize)]
struct Focused {
    index: i64,
    what: String,
    outline: String,
    width: f64,
    color: String,
    background: Option<String>,
    inside: bool,
}

async fn focused(browser: &Browser) -> Done<Option<Focused>> {
    let found = browser.run(FOCUSED, json!([])).await?;
    Ok(serde_json::from_value(found)?)
}

/// Loads the page again, so that the tab key begins at its top.
async fn from_the_top(browser: &Browser, address: &str) -> Done<usize> {
    browser.go("about:blank").await?;
    browser.go(address).await?;
    super::list_controls(browser).await?;
    let count = browser
        .run("return window.__controls.length;", json!([]))
        .await?;
    Ok(count
        .as_u64()
        .and_then(|count| count.try_into().ok())
        .ok_or("no count")?)
}

pub(crate) async fn look(browser: &Browser, address: &str) -> Done<Vec<String>> {
    let mut problems = skip_link(browser, address).await?;
    problems.extend(every_control(browser, address).await?);
    Ok(problems)
}

async fn skip_link(browser: &Browser, address: &str) -> Done<Vec<String>> {
    from_the_top(browser, address).await?;
    browser.press(TAB).await?;
    if browser.run(ON_THE_SKIP_LINK, json!([])).await? != Value::Bool(true) {
        let first = focused(browser).await?.map(|focused| focused.what);
        return Ok(vec![format!(
            "the first element that takes the focus is not the skip link: {first:?}"
        )]);
    }
    browser.press(ENTER).await?;
    let went = browser
        .until("return location.hash === '#' + document.querySelector('main').id;")
        .await?;
    if !went {
        return Ok(vec!["using the skip link leads nowhere".to_owned()]);
    }
    browser.press(TAB).await?;
    let found = browser.run(PAST_THE_HEADER, json!([])).await?;
    if found["right"] == Value::Bool(true) {
        return Ok(Vec::new());
    }
    Ok(vec![format!(
        "after the skip link the tab key reached {} and not {}",
        found["got"], found["expected"]
    )])
}

async fn every_control(browser: &Browser, address: &str) -> Done<Vec<String>> {
    let count = from_the_top(browser, address).await?;
    let mut problems = Vec::new();
    for expected in 0..count {
        browser.press(TAB).await?;
        let Some(focused) = focused(browser).await? else {
            problems.push(format!(
                "the focus left the page after {expected} of {count} links and controls"
            ));
            return Ok(problems);
        };
        if usize::try_from(focused.index).ok() != Some(expected) {
            // What follows would only repeat this.
            problems.push(format!(
                "press {} of the tab key reached {}, number {} of the document, and not number {}",
                expected + 1,
                focused.what,
                focused.index + 1,
                expected + 1
            ));
            return Ok(problems);
        }
        problems.extend(seen(&focused));
    }
    // One press more takes the focus away from the last of them.
    browser.press(TAB).await?;
    if let Some(focused) = focused(browser).await? {
        problems.extend(after_the_last(focused.index, &focused.what, count));
    }
    Ok(problems)
}

/// What is wrong when an element has the focus one press after the last of
/// `count` links and controls; `index` is its place among them, or -1. Where
/// the focus goes when it leaves the last one is the browser's business: it
/// may be on no element, or go round to the first. A page can do two things
/// wrong: keep it on the last one, or move it to any other element.
pub(crate) fn after_the_last(index: i64, what: &str, count: usize) -> Option<String> {
    let last = count
        .checked_sub(1)
        .and_then(|last| i64::try_from(last).ok());
    if last == Some(index) {
        Some(format!(
            "{what} is the last link or control and keeps the focus"
        ))
    } else if index == 0 {
        None
    } else {
        Some(format!(
            "after the last link or control the focus went on to {what}, which is not the first"
        ))
    }
}

/// What is wrong with how an element shows that it has the focus.
fn seen(focused: &Focused) -> Vec<String> {
    let what = &focused.what;
    let mut problems = Vec::new();
    if !focused.inside {
        problems.push(format!(
            "{what} has the focus outside of the visible area of the window"
        ));
    }
    if focused.outline == "none" || focused.width < 2.0 {
        problems.push(format!(
            "{what} has the focus without an outline of 2 pixels: {} {} pixels",
            focused.outline, focused.width
        ));
        return problems;
    }
    let ratio = focused
        .background
        .as_deref()
        .and_then(|background| contrast(&focused.color, background));
    if ratio.is_none_or(|ratio| ratio < 3.0) {
        problems.push(format!(
            "{what} has an outline of {} on {:?}: a contrast of {ratio:?}, less than 3 to 1",
            focused.color, focused.background
        ));
    }
    problems
}

/// The contrast of two opaque colors as the browser writes them, or nothing
/// when one of them is written otherwise or is not opaque.
pub(crate) fn contrast(one: &str, other: &str) -> Option<f64> {
    let (one, other) = (luminance(one)?, luminance(other)?);
    Some((one.max(other) + 0.05) / (one.min(other) + 0.05))
}

/// The relative luminance of WCAG, of `rgb(r, g, b)`.
fn luminance(color: &str) -> Option<f64> {
    let parts = color.strip_prefix("rgb(")?.strip_suffix(')')?;
    let mut channels = parts.split(',').map(|part| {
        let value = f64::from(part.trim().parse::<u8>().ok()?) / 255.0;
        Some(if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        })
    });
    let red = channels.next()??;
    let green = channels.next()??;
    let blue = channels.next()??;
    channels
        .next()
        .is_none()
        .then_some(0.2126 * red + 0.7152 * green + 0.0722 * blue)
}
