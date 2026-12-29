//! Check 2, reflow: a narrow page does not scroll sideways.

use serde_json::json;

use crate::driver::{Browser, Done};

/// The width that can be scrolled, the width that is visible, and the first
/// elements that reach past it.
const LOOK: &str = "
const page = document.documentElement;
const wide = Array.from(document.body.querySelectorAll('*'))
  .filter((element) => element.getBoundingClientRect().right > page.clientWidth + 0.5)
  .slice(0, 5)
  .map((element) => element.tagName.toLowerCase() + (element.className ? `.${element.className}` : ''));
return { scroll: page.scrollWidth, client: page.clientWidth, wide };
";

pub(crate) async fn look(browser: &Browser) -> Done<Vec<String>> {
    let found = browser.run(LOOK, json!([])).await?;
    let (Some(scroll), Some(client)) = (found["scroll"].as_i64(), found["client"].as_i64()) else {
        return Err(format!("not two widths: {found}").into());
    };
    if scroll <= client {
        return Ok(Vec::new());
    }
    Ok(vec![format!(
        "the page scrolls sideways: {scroll} pixels wide, {client} visible; past the edge: {}",
        found["wide"]
    )])
}
