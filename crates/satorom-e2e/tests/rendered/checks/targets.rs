//! Check 4, targets: every link and control is at least 24 by 24 pixels,
//! except a link inside running text.

use serde_json::json;

use crate::driver::{Browser, Done};

/// A link is inside running text when the block that holds it also holds
/// text that belongs to no link and no control, white space not counted.
const LOOK: &str = "
const within = new Set(['inline', 'contents', 'ruby', 'ruby-base', 'ruby-text',
  'ruby-base-container', 'ruby-text-container']);
const blockOf = (element) => {
  let block = element.parentElement;
  while (block && within.has(getComputedStyle(block).display)) {
    block = block.parentElement;
  }
  return block;
};
const inRunningText = (link) => {
  const texts = document.createTreeWalker(blockOf(link), NodeFilter.SHOW_TEXT);
  for (let text = texts.nextNode(); text; text = texts.nextNode()) {
    const holder = text.parentElement;
    if (text.textContent.trim() &&
        !holder.closest('a[href], button, input, select, textarea, summary') &&
        holder.checkVisibility({ visibilityProperty: true })) {
      return true;
    }
  }
  return false;
};
return window.__controls.flatMap((element) => {
  const { width, height } = element.getBoundingClientRect();
  if ((width >= 23.99 && height >= 23.99) ||
      (element.tagName === 'A' && inRunningText(element))) {
    return [];
  }
  return [`${window.__describe(element)} is ${width.toFixed(1)} by ${height.toFixed(1)} pixels`];
});
";

pub(crate) async fn look(browser: &Browser) -> Done<Vec<String>> {
    super::list_controls(browser).await?;
    let found = browser.run(LOOK, json!([])).await?;
    Ok(serde_json::from_value(found)?)
}
