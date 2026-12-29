//! What keeps the list of pages from falling behind the site: a link that
//! stays on the site leads to a kind of page that is checked.

use serde_json::json;

use crate::driver::{Browser, Done};
use crate::pages::kind;

pub(crate) async fn look(browser: &Browser, origin: &str, kinds: &[String]) -> Done<Vec<String>> {
    let found = browser
        .run(
            "return Array.from(document.querySelectorAll('a[href], area[href]'), (a) => a.href);",
            json!([]),
        )
        .await?;
    let addresses: Vec<String> = serde_json::from_value(found)?;
    Ok(addresses
        .iter()
        .filter_map(|address| address.strip_prefix(origin))
        .filter(|path| !kinds.contains(&kind(path)))
        .map(|path| format!("a link leads to {path}, a kind of page that is not checked"))
        .collect())
}
