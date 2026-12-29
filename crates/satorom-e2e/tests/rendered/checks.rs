//! The checks, each on the page that the browser shows now. A check returns
//! what it found, one line for each finding, and nothing when it found
//! nothing.

pub(crate) mod axe;
pub(crate) mod keyboard;
pub(crate) mod links;
pub(crate) mod reflow;
pub(crate) mod targets;

use serde_json::json;

use crate::driver::{Browser, Done};

/// Lists the links and controls of the page for the checks that need them.
async fn list_controls(browser: &Browser) -> Done<()> {
    browser
        .run(include_str!("checks/controls.js"), json!([]))
        .await?;
    Ok(())
}
