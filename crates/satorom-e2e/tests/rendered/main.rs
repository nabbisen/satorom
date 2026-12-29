//! Every kind of page of the site, in every language, in a real browser.
//!
//! Four checks, each in the light theme and in the dark one, and for each a
//! page that is broken in one way, on which the check has to report. A check
//! that has never failed proves nothing. No check here says that the site
//! works with a screen reader.
//!
//! The tests need a browser and its driver: the gate `e2e` runs them.

mod checks;
mod driver;
mod pages;
mod processes;
mod site;
#[cfg(test)]
#[path = "../../../satorom-store/src/testing/stops.rs"]
mod stops;

use std::io::{self, Write as _};

use serde_json::{Value, json};

use self::checks::{axe, keyboard, links, reflow, targets};
use self::driver::{Browser, Done, Theme};
use self::pages::{every_page, kind, kinds};
use self::site::{Served, demonstration, one_page};
use self::stops::again_if_stopped;

/// The inner sizes of the two windows.
const NARROW: (i64, i64) = (320, 800);
const WIDE: (i64, i64) = (1280, 800);
const BOTH: [(i64, i64); 2] = [NARROW, WIDE];

/// Says something that is seen also when a test passes.
fn report(what: &str) {
    // Nothing to do where the standard error stream cannot be written to.
    writeln!(io::stderr(), "{what}").ok();
}

/// A browser of a theme, after a look that the pages see that theme.
async fn browser_of(theme: Theme, site: &Served) -> Done<Browser> {
    let browser = Browser::start(theme).await?;
    browser.go(&site.url("/")).await?;
    let dark = browser
        .run(
            "return matchMedia('(prefers-color-scheme: dark)').matches;",
            json!([]),
        )
        .await?;
    if dark != Value::Bool(theme == Theme::Dark) {
        return Err(format!("the pages do not see the {theme:?} theme").into());
    }
    Ok(browser)
}

/// Gives the window a size and makes sure that it has it.
async fn size(browser: &Browser, (width, height): (i64, i64)) -> Done<()> {
    browser.window(width, height).await?;
    let has = browser.inner_size().await?;
    if has != (width, height) {
        return Err(format!("the window is {has:?} and not {width} by {height}").into());
    }
    Ok(())
}

/// Opens every page of the demonstration in every window of a theme, and
/// gathers what a check says about each.
async fn on_every_page(
    theme: Theme,
    windows: &[(i64, i64)],
    check: impl AsyncFn(&Browser, &Served, &str) -> Done<Vec<String>>,
) -> Done<Vec<String>> {
    let site = demonstration().await?;
    let browser = browser_of(theme, &site).await?;
    let mut problems = Vec::new();
    for &window in windows {
        size(&browser, window).await?;
        for path in every_page().await? {
            let address = site.url(&path);
            browser.go(&address).await?;
            // What is checked is the page that the list means, and not the
            // page that says that there is none.
            let status = browser
                .run(
                    "return performance.getEntriesByType('navigation')[0].responseStatus;",
                    json!([]),
                )
                .await?;
            let expected = if path.ends_with("/no-such-page") {
                404
            } else {
                200
            };
            let mut found = check(&browser, &site, &address).await?;
            if status != json!(expected) {
                found.push(format!("answered {status} and not {expected}"));
            }
            problems.extend(
                found
                    .into_iter()
                    .map(|one| format!("{path} ({} wide, {theme:?}): {one}", window.0)),
            );
        }
    }
    browser.end().await?;
    Ok(problems)
}

async fn second_opinion(theme: Theme) -> Done<Vec<String>> {
    let axe = axe::Axe::of_the_gate()?;
    on_every_page(theme, &BOTH, async |browser, _, address| {
        let opinion = axe.look(browser).await?;
        for one in opinion.incomplete {
            report(&format!(
                "axe-core could not decide, {address} ({theme:?}): {one}"
            ));
        }
        Ok(opinion.violations)
    })
    .await
}

async fn sideways(theme: Theme) -> Done<Vec<String>> {
    on_every_page(theme, &[NARROW], async |browser, _, _| {
        reflow::look(browser).await
    })
    .await
}

async fn by_keyboard(theme: Theme) -> Done<Vec<String>> {
    on_every_page(theme, &BOTH, async |browser, _, address| {
        keyboard::look(browser, address).await
    })
    .await
}

async fn small_targets(theme: Theme) -> Done<Vec<String>> {
    on_every_page(theme, &BOTH, async |browser, _, _| {
        targets::look(browser).await
    })
    .await
}

/// Fails with every finding, one a line.
fn none(found: &[String]) {
    assert!(
        found.is_empty(),
        "{} findings:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// Shows one page to a check, in a narrow window of the light theme.
async fn on_one_page(
    html: &'static str,
    check: impl AsyncFn(&Browser, &str) -> Done<Vec<String>>,
) -> Done<Vec<String>> {
    let site = one_page(html).await?;
    let browser = browser_of(Theme::Light, &site).await?;
    size(&browser, NARROW).await?;
    let address = site.url("/");
    browser.go(&address).await?;
    let found = check(&browser, &address).await?;
    browser.end().await?;
    Ok(found)
}

/// One finding that holds these words, and nothing else.
fn one_finding(found: &[String], words: &str) {
    assert!(
        found.len() == 1 && found[0].contains(words),
        "expected one finding with {words:?}: {found:#?}"
    );
}

// ---------------------------------------------------------------------
// The pages of the demonstration
// ---------------------------------------------------------------------

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn axe_core_finds_no_violation_on_any_page_in_the_light_theme() -> io::Result<()> {
    again_if_stopped(async || {
        let found = second_opinion(Theme::Light).await;
        none(&found.expect("a browser that can be asked"));
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn axe_core_finds_no_violation_on_any_page_in_the_dark_theme() -> io::Result<()> {
    again_if_stopped(async || {
        let found = second_opinion(Theme::Dark).await;
        none(&found.expect("a browser that can be asked"));
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn no_page_scrolls_sideways_in_a_narrow_window_in_the_light_theme() -> io::Result<()> {
    again_if_stopped(async || {
        let found = sideways(Theme::Light).await;
        none(&found.expect("a browser that can be asked"));
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn no_page_scrolls_sideways_in_a_narrow_window_in_the_dark_theme() -> io::Result<()> {
    again_if_stopped(async || {
        let found = sideways(Theme::Dark).await;
        none(&found.expect("a browser that can be asked"));
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn the_keyboard_reaches_every_link_and_control_in_order_and_shows_where_it_is_in_the_light_theme()
-> io::Result<()> {
    again_if_stopped(async || {
        let found = by_keyboard(Theme::Light).await;
        none(&found.expect("a browser that can be asked"));
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn the_keyboard_reaches_every_link_and_control_in_order_and_shows_where_it_is_in_the_dark_theme()
-> io::Result<()> {
    again_if_stopped(async || {
        let found = by_keyboard(Theme::Dark).await;
        none(&found.expect("a browser that can be asked"));
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn every_link_and_control_is_24_pixels_each_way_but_a_link_in_running_text_in_the_light_theme()
-> io::Result<()> {
    again_if_stopped(async || {
        let found = small_targets(Theme::Light).await;
        none(&found.expect("a browser that can be asked"));
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn every_link_and_control_is_24_pixels_each_way_but_a_link_in_running_text_in_the_dark_theme()
-> io::Result<()> {
    again_if_stopped(async || {
        let found = small_targets(Theme::Dark).await;
        none(&found.expect("a browser that can be asked"));
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn every_link_of_every_checked_page_leads_to_a_kind_of_page_that_is_checked() -> io::Result<()> {
    again_if_stopped(async || {
        let kinds = kinds(&every_page().await.expect("the list of pages"));
        let found = on_every_page(Theme::Light, &[WIDE], async |browser, site, _| {
            links::look(browser, &site.origin(), &kinds).await
        })
        .await;
        none(&found.expect("a browser that can be asked"));
    })
}

// ---------------------------------------------------------------------
// Each check finds a page that is broken in its way
// ---------------------------------------------------------------------

/// A page on which the four checks find nothing: the start of the others.
macro_rules! page {
    ($style:literal, $header:literal, $main:literal) => {
        concat!(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">",
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">",
            "<title>A page of a test</title><style>",
            "body { margin: 0; background: #ffffff; color: #000000 } ",
            "a, button { display: inline-block; min-width: 24px; min-height: 24px } ",
            ":focus-visible { outline: 4px solid #000000 } ",
            $style,
            "</style></head><body>",
            $header,
            "<main id=\"main\" tabindex=\"-1\"><h1>A page</h1>",
            $main,
            "</main></body></html>"
        )
    };
}

const SKIP: &str = "<a href=\"#main\">Skip to the content</a>";
const SOUND: &str = page!(
    "",
    "<a href=\"#main\">Skip to the content</a><header><a href=\"/one\">One</a></header>",
    "<p><a href=\"/two\">Two</a></p><button type=\"button\">Three</button>"
);

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_page_without_a_fault_passes_the_four_checks() -> io::Result<()> {
    again_if_stopped(async || {
        assert!(SOUND.contains(SKIP));
        let axe = axe::Axe::of_the_gate().expect("axe-core");
        let found = on_one_page(SOUND, async |browser, address| {
            let mut found = axe.look(browser).await?.violations;
            found.extend(reflow::look(browser).await?);
            found.extend(targets::look(browser).await?);
            found.extend(keyboard::look(browser, address).await?);
            Ok(found)
        })
        .await
        .expect("a browser that can be asked");
        assert!(found.is_empty(), "{found:#?}");
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn axe_core_reports_an_image_without_a_text() -> io::Result<()> {
    again_if_stopped(async || {
        let axe = axe::Axe::of_the_gate().expect("axe-core");
        let broken = page!(
            "",
            "",
            "<img src=\"data:image/gif;base64,R0lGODlhAQABAAAAACw=\">"
        );
        let found = on_one_page(broken, async |browser, _| {
            Ok(axe.look(browser).await?.violations)
        })
        .await
        .expect("a browser that can be asked");
        one_finding(&found, "image-alt");
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_page_wider_than_the_window_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            "",
            "",
            "<div class=\"wide\" style=\"width: 400px\">Wide</div>"
        );
        let found = on_one_page(broken, async |browser, _| reflow::look(browser).await)
            .await
            .expect("a browser that can be asked");
        one_finding(&found, "scrolls sideways");
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_small_link_on_its_own_is_reported_and_one_inside_running_text_is_not() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            ".small { display: inline; min-width: 0; min-height: 0; font-size: 10px }",
            "",
            "<p><a class=\"small\" href=\"/alone\">Alone</a></p>\
             <p>Read <a class=\"small\" href=\"/within\">this</a> first.</p>"
        );
        let found = on_one_page(broken, async |browser, _| targets::look(browser).await)
            .await
            .expect("a browser that can be asked");
        one_finding(&found, "/alone");
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_small_control_inside_running_text_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            ".small { min-width: 0; min-height: 0; width: 20px; height: 20px; padding: 0 }",
            "",
            "<p>Press <button class=\"small\" type=\"button\">x</button> to go on.</p>"
        );
        let found = on_one_page(broken, async |browser, _| targets::look(browser).await)
            .await
            .expect("a browser that can be asked");
        one_finding(&found, "20.0 by 20.0");
    })
}

/// What the keyboard check says about a broken page.
async fn keyboard_on(broken: &'static str) -> Done<Vec<String>> {
    on_one_page(broken, async |browser, address| {
        keyboard::look(browser, address).await
    })
    .await
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_page_without_a_skip_link_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!("", "<header><a href=\"/one\">One</a></header>", "");
        one_finding(
            &keyboard_on(broken)
                .await
                .expect("a browser that can be asked"),
            "is not the skip link",
        );
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_control_that_the_tab_key_passes_over_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            "",
            "<a href=\"#main\">Skip to the content</a>",
            "<button type=\"button\" tabindex=\"-1\">Passed over</button> <a href=\"/two\">Two</a>"
        );
        let found = keyboard_on(broken)
            .await
            .expect("a browser that can be asked");
        assert!(
            found.iter().any(|one| one.contains("Passed over")),
            "{found:#?}"
        );
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn an_order_that_is_not_that_of_the_document_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            "",
            "<a href=\"#main\" tabindex=\"1\">Skip to the content</a>",
            "<a href=\"/one\">One</a> <a href=\"/two\" tabindex=\"2\">Two</a>"
        );
        let found = keyboard_on(broken)
            .await
            .expect("a browser that can be asked");
        assert!(
            found
                .iter()
                .any(|one| one.contains("press 2 of the tab key")),
            "{found:#?}"
        );
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_last_element_that_keeps_the_focus_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            "",
            "<a href=\"#main\">Skip to the content</a>",
            "<button type=\"button\" \
             onkeydown=\"if (event.key === 'Tab') event.preventDefault()\">Held</button>"
        );
        one_finding(
            &keyboard_on(broken)
                .await
                .expect("a browser that can be asked"),
            "keeps the focus",
        );
    })
}

/// Some browsers go round to the top after the last element and some do not.
/// A page that does it itself shows that both pass, whatever browser runs.
#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_focus_that_goes_round_to_the_first_link_passes() -> io::Result<()> {
    again_if_stopped(async || {
        let sound = page!(
            "",
            "<a href=\"#main\">Skip to the content</a>",
            "<a href=\"/two\" onkeydown=\"if (event.key === 'Tab') \
             { event.preventDefault(); document.querySelector('a').focus(); }\">Two</a>"
        );
        let found = keyboard_on(sound)
            .await
            .expect("a browser that can be asked");
        assert!(found.is_empty(), "{found:#?}");
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_focus_without_an_outline_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            "[href=\"/two\"]:focus-visible { outline: none }",
            "<a href=\"#main\">Skip to the content</a>",
            "<a href=\"/two\">Two</a>"
        );
        one_finding(
            &keyboard_on(broken)
                .await
                .expect("a browser that can be asked"),
            "without an outline",
        );
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn an_outline_that_is_too_pale_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            "[href=\"/two\"]:focus-visible { outline-color: #dddddd }",
            "<a href=\"#main\">Skip to the content</a>",
            "<a href=\"/two\">Two</a>"
        );
        one_finding(
            &keyboard_on(broken)
                .await
                .expect("a browser that can be asked"),
            "less than 3 to 1",
        );
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_focus_outside_of_the_visible_area_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            ".away { position: fixed; top: -100px; left: 0 }",
            "<a href=\"#main\">Skip to the content</a>",
            "<a class=\"away\" href=\"/two\">Two</a>"
        );
        one_finding(
            &keyboard_on(broken)
                .await
                .expect("a browser that can be asked"),
            "outside of the visible area",
        );
    })
}

#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn a_link_to_a_kind_of_page_that_is_not_checked_is_reported() -> io::Result<()> {
    again_if_stopped(async || {
        let broken = page!(
            "",
            "",
            "<a href=\"/ja/unheard-of\">New</a> <a href=\"/en/places?page=3\">Known</a> \
             <a href=\"https://example.org/elsewhere\">Elsewhere</a>"
        );
        let kinds = kinds(&every_page().await.expect("the list of pages"));
        let found = on_one_page(broken, async |browser, address| {
            links::look(browser, address.trim_end_matches('/'), &kinds).await
        })
        .await
        .expect("a browser that can be asked");
        one_finding(&found, "/ja/unheard-of");
    })
}

// ---------------------------------------------------------------------
// The browser is kept to the site
// ---------------------------------------------------------------------

/// Tried with the one name that leads to this machine as well, so that
/// nothing is sent anywhere also when the browser is not held.
#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn the_browser_resolves_no_name_not_even_that_of_this_machine() -> io::Result<()> {
    again_if_stopped(async || {
        let site = one_page(SOUND).await.expect("a page to serve");
        let browser = browser_of(Theme::Light, &site)
            .await
            .expect("a browser that can be asked");
        let by_name = site.url("/").replace("127.0.0.1", "localhost");
        let refused = browser.go(&by_name).await.expect_err("no name is resolved");
        assert!(
            refused.to_string().contains("ERR_NAME_NOT_RESOLVED"),
            "{refused}"
        );
        browser.end().await.expect("an end");
    })
}

/// The browser runs a script that was downloaded, so its sandbox is looked at
/// while it runs, and not believed: see `processes::not_held`.
#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn every_renderer_of_the_browser_is_held_by_its_sandbox() -> io::Result<()> {
    again_if_stopped(async || {
        let site = one_page(SOUND).await.expect("a page to serve");
        let browser = browser_of(Theme::Light, &site)
            .await
            .expect("a browser that can be asked");
        let found = browser.not_held_by_its_sandbox().await;
        none(&found);
        browser.end().await.expect("an end");
    })
}

// ---------------------------------------------------------------------
// What the gate says about the machine
// ---------------------------------------------------------------------

/// The fonts that the browser drew the text of an element with.
async fn fonts(browser: &Browser, selector: &str) -> Done<Vec<String>> {
    browser.devtools("DOM.enable", json!({})).await?;
    browser.devtools("CSS.enable", json!({})).await?;
    let document = browser.devtools("DOM.getDocument", json!({})).await?;
    let node = browser
        .devtools(
            "DOM.querySelector",
            json!({"nodeId": document["root"]["nodeId"], "selector": selector}),
        )
        .await?;
    let found = browser
        .devtools(
            "CSS.getPlatformFontsForNode",
            json!({"nodeId": node["nodeId"]}),
        )
        .await?;
    Ok(found["fonts"]
        .as_array()
        .ok_or("no list of fonts")?
        .iter()
        .map(|font| format!("{} ({} glyphs)", font["familyName"], font["glyphCount"]))
        .collect())
}

/// Names them; no check passes or fails by what they are.
#[test]
#[ignore = "needs a browser: run the gate e2e"]
fn the_gate_says_which_browser_and_fonts_drew_the_pages() -> io::Result<()> {
    again_if_stopped(async || {
        let said: Done<()> = async {
            let site = demonstration().await?;
            let browser = browser_of(Theme::Light, &site).await?;
            report(&format!("e2e: browser {}", browser.version));
            for (language, path) in [("Japanese", "/ja/about"), ("Latin", "/en/about")] {
                browser.go(&site.url(path)).await?;
                let fonts = fonts(&browser, "main p").await?;
                report(&format!("e2e: {language} text drawn with {fonts:?}"));
            }
            browser.end().await
        }
        .await;
        said.expect("a browser that can be asked");
    })
}

// ---------------------------------------------------------------------
// What needs no browser
// ---------------------------------------------------------------------

#[test]
fn the_kind_of_a_page_leaves_out_the_language_the_identifier_and_the_query() {
    assert_eq!(kind("/ja/"), "/");
    assert_eq!(kind("/"), "/");
    assert_eq!(kind("/ja-simple/places?area=999997&page=2"), "/places");
    assert_eq!(
        kind("/en/places/00000000-0000-4000-8000-000000000000#source"),
        "/places/{id}"
    );
    assert_eq!(kind("/en/places/not-a-place"), "/places/not-a-place");
    assert_eq!(kind("/fr/about"), "/fr/about");
}

#[test]
fn the_list_holds_every_kind_of_page_in_every_language() -> io::Result<()> {
    again_if_stopped(async || {
        let pages = every_page().await.expect("the list of pages");
        assert_eq!(pages.len(), 3 * 11, "{pages:#?}");
        assert_eq!(
            kinds(&pages),
            [
                "/",
                "/about",
                "/accessibility",
                "/no-such-page",
                "/places",
                "/places/{id}",
                "/sources",
            ]
        );
    })
}

#[test]
fn after_the_last_element_the_focus_may_only_leave_or_go_round_to_the_first() {
    let wrong = |index, count| keyboard::after_the_last(index, "it", count);
    assert_eq!(wrong(0, 3), None, "round to the first");
    assert!(wrong(2, 3).is_some_and(|one| one.contains("keeps the focus")));
    for elsewhere in [1, -1] {
        assert!(wrong(elsewhere, 3).is_some_and(|one| one.contains("went on to")));
    }
    // With one only, going round cannot be told from a trap.
    assert!(wrong(0, 1).is_some_and(|one| one.contains("keeps the focus")));
    assert!(wrong(-1, 0).is_some());
}

#[test]
fn the_contrast_of_two_colors_is_that_of_wcag() {
    let ratio = |one, other| keyboard::contrast(one, other).map(|ratio| (ratio * 100.0).round());
    assert_eq!(ratio("rgb(0, 0, 0)", "rgb(255, 255, 255)"), Some(2100.0));
    assert_eq!(
        ratio("rgb(255, 255, 255)", "rgb(255, 255, 255)"),
        Some(100.0)
    );
    assert_eq!(
        ratio("rgb(119, 119, 119)", "rgb(255, 255, 255)"),
        Some(448.0)
    );
    // A color that is not opaque cannot be judged by itself.
    assert_eq!(ratio("rgba(0, 0, 0, 0.5)", "rgb(255, 255, 255)"), None);
}
