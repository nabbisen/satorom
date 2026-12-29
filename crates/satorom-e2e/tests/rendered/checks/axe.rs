//! Check 1, a second opinion: axe-core, limited to the rules of WCAG.

use std::fs;

use serde_json::{Value, json};

use crate::driver::{Browser, Done, setting};

/// The rules that are asked, by their tags.
const TAGS: [&str; 5] = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

/// Runs the rules and returns, for each element that a rule names, one line.
const RUN: &str = "
return axe.run(document, { runOnly: { type: 'tag', values: arguments[0] } }).then((results) => {
  const lines = (found) =>
    found.flatMap((result) =>
      result.nodes.map((node) => `${result.id}: ${node.target.join(' ')}`));
  return { violations: lines(results.violations), incomplete: lines(results.incomplete) };
});
";

/// The script of axe-core, which the gate downloaded and checked.
#[derive(Debug)]
pub(crate) struct Axe(String);

/// What axe-core says about a page: what it holds to be wrong, and what it
/// could not decide.
#[derive(Debug)]
pub(crate) struct Opinion {
    pub(crate) violations: Vec<String>,
    pub(crate) incomplete: Vec<String>,
}

impl Axe {
    pub(crate) fn of_the_gate() -> Done<Self> {
        Ok(Self(fs::read_to_string(setting("SATOROM_E2E_AXE")?)?))
    }

    pub(crate) async fn look(&self, browser: &Browser) -> Done<Opinion> {
        browser.run(&self.0, json!([])).await?;
        let found = browser.run(RUN, json!([TAGS])).await?;
        Ok(Opinion {
            violations: lines(&found["violations"])?,
            incomplete: lines(&found["incomplete"])?,
        })
    }
}

fn lines(value: &Value) -> Done<Vec<String>> {
    Ok(serde_json::from_value(value.clone())?)
}
