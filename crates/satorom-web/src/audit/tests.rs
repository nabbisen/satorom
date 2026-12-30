//! The checks are checked: a page that is built well passes all of them, and
//! each way of breaking it is found by the check that is there to find it.
//! A check that cannot fail would prove nothing about the pages of the site.

use super::{Finding, audit, is_japanese};

/// A small page with everything the pages of the site have.
const GOOD: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Places | satorom</title>
<link rel="stylesheet" href="/assets/site.css">
</head>
<body>
<a class="skip" href="#main">Skip to main content</a>
<header>
<p><a href="/en/">satorom</a></p>
<nav aria-label="Site"><ul><li><a href="/en/" aria-current="page">Home</a></li><li><a href="/en/sources">Data sources</a></li></ul></nav>
<nav aria-label="Language"><ul><li><a href="/ja/" lang="ja" hreflang="ja">日本語</a></li></ul></nav>
</header>
<main id="main">
<h1>Places</h1>
<form method="get" action="/en/places" role="search" aria-labelledby="filter-title">
<h2 id="filter-title">Narrow the list</h2>
<div><label for="area">Area</label><select id="area" name="area"><option value="">All areas</option><option value="999997" lang="ja">見本市</option></select></div>
<fieldset aria-describedby="hint"><legend>Facilities</legend><p id="hint">Only places with all of them.</p>
<div><input id="having-0" type="checkbox" name="having" value="a"><label for="having-0">Toilet for wheelchair users</label></div>
</fieldset>
<p><button type="submit">Show places</button></p>
</form>
<section>
<h2>Results</h2>
<ul role="list"><li><h3><a href="/en/places/1"><span lang="ja">中央公園トイレ</span></a></h3>
<dl><div><dt>Kind</dt><dd>Public toilet</dd></div><div><dt>Date</dt><dd><time datetime="2026-11-27">27 November 2026</time></dd></div></dl></li></ul>
<p><a href="https://example.org/" rel="external noreferrer">Source (external site)</a></p>
</section>
</main>
<footer><p>satorom</p></footer>
</body>
</html>"##;

/// The good page with some of its text replaced.
fn broken(replacements: &[(&str, &str)]) -> String {
    let mut page = GOOD.to_owned();
    for (old, new) in replacements {
        assert!(page.contains(old), "the good page does not contain {old:?}");
        page = page.replace(old, new);
    }
    page
}

fn checks(findings: &[Finding]) -> Vec<&'static str> {
    findings.iter().map(|finding| finding.check).collect()
}

/// Asserts that breaking the good page in one way is found by one check.
fn assert_found(check: &str, replacements: &[(&str, &str)]) {
    let findings = audit(&broken(replacements), "en");
    assert!(
        checks(&findings).contains(&check),
        "{check} did not find {replacements:?}; found only {findings:#?}"
    );
}

#[test]
fn a_well_built_page_passes_every_check() {
    assert_eq!(audit(GOOD, "en"), []);
}

#[test]
fn the_same_page_in_japanese_passes_as_well() {
    let page = broken(&[
        (r#"<html lang="en">"#, r#"<html lang="ja">"#),
        (r#"href="/en/sources""#, r#"href="/ja/sources""#),
    ]);
    assert_eq!(audit(&page, "ja"), []);
}

#[test]
fn markup_that_a_browser_has_to_repair_is_found() {
    assert_found("parsing-4.1.1", &[("<h1>Places</h1>", "<h1>Places</h2>")]);
    assert_found(
        "parsing-4.1.1",
        &[(r#"<main id="main">"#, r#"<main id="main" id="other">"#)],
    );
}

#[test]
fn a_missing_or_wrong_language_of_the_page_is_found() {
    assert_found(
        "language-of-page-3.1.1",
        &[(r#"<html lang="en">"#, "<html>")],
    );
    assert_found(
        "language-of-page-3.1.1",
        &[(r#"<html lang="en">"#, r#"<html lang="ja">"#)],
    );
}

#[test]
fn a_missing_title_is_found() {
    assert_found(
        "page-titled-2.4.2",
        &[("<title>Places | satorom</title>", "")],
    );
    assert_found(
        "nothing-empty",
        &[("<title>Places | satorom</title>", "<title></title>")],
    );
}

#[test]
fn a_viewport_that_is_missing_or_stops_zooming_is_found() {
    let viewport = "width=device-width, initial-scale=1";
    assert_found(
        "resize-text-1.4.4",
        &[(viewport, "width=device-width, user-scalable=no")],
    );
    assert_found(
        "resize-text-1.4.4",
        &[(viewport, "width=device-width, maximum-scale=1")],
    );
    assert_found("resize-text-1.4.4", &[(viewport, "width=1024")]);
}

#[test]
fn headings_out_of_order_are_found() {
    assert_found("headings-1.3.1", &[("<h1>Places</h1>", "<h2>Places</h2>")]);
    assert_found(
        "headings-1.3.1",
        &[("<h2>Results</h2>", "<h1>Results</h1>")],
    );
    assert_found(
        "headings-1.3.1",
        &[("<h2>Results</h2>", "<h4>Results</h4>")],
    );
    assert_found(
        "headings-1.3.1",
        &[
            ("<h1>Places</h1>", ""),
            (
                r#"<p><a href="/en/">satorom</a></p>"#,
                r#"<h1><a href="/en/">satorom</a></h1>"#,
            ),
        ],
    );
}

#[test]
fn missing_and_unnamed_landmarks_are_found() {
    assert_found(
        "landmarks-1.3.1",
        &[
            (r#"<main id="main">"#, r#"<div id="main">"#),
            ("</main>", "</div>"),
        ],
    );
    assert_found("landmarks-1.3.1", &[("<footer>", "<p>Outside</p><footer>")]);
    assert_found(
        "landmarks-1.3.1",
        &[(r#"<nav aria-label="Site">"#, "<nav>")],
    );
    assert_found(
        "landmarks-1.3.1",
        &[(r#"aria-label="Language""#, r#"aria-label="Site""#)],
    );
    assert_found(
        "landmarks-1.3.1",
        &[(r#" aria-labelledby="filter-title""#, "")],
    );
}

#[test]
fn a_skip_link_that_does_not_lead_to_the_content_is_found() {
    assert_found(
        "bypass-blocks-2.4.1",
        &[(r##"href="#main""##, r##"href="#filter-title""##)],
    );
    assert_found(
        "bypass-blocks-2.4.1",
        &[(
            r##"<a class="skip" href="#main">Skip to main content</a>"##,
            "",
        )],
    );
}

#[test]
fn names_given_twice_and_references_to_nothing_are_found() {
    assert_found(
        "unique-ids-4.1.1",
        &[(r#"<p id="hint">"#, r#"<p id="area">"#)],
    );
    assert_found(
        "references-1.3.1",
        &[(r#"aria-describedby="hint""#, r#"aria-describedby="gone""#)],
    );
    assert_found(
        "references-1.3.1",
        &[(r#"<label for="area">"#, r#"<label for="region">"#)],
    );
    assert_found(
        "references-1.3.1",
        &[(r##"href="#main""##, r##"href="#content""##)],
    );
}

#[test]
fn controls_without_labels_are_found() {
    assert_found("labels-3.3.2", &[(r#"<label for="area">Area</label>"#, "")]);
    assert_found(
        "labels-3.3.2",
        &[(
            r#"<label for="area">Area</label>"#,
            r#"<label for="area"> </label>"#,
        )],
    );
    assert_found(
        "labels-3.3.2",
        &[(
            r#"<select id="area" name="area">"#,
            r#"<select name="area">"#,
        )],
    );
    assert_found("labels-3.3.2", &[("<legend>Facilities</legend>", "")]);
    assert_found(
        "labels-3.3.2",
        &[
            (
                r#"<fieldset aria-describedby="hint"><legend>Facilities</legend>"#,
                "<div>",
            ),
            ("</fieldset>", "</div>"),
        ],
    );
    assert_found(
        "labels-3.3.2",
        &[(r#"<p><button type="submit">Show places</button></p>"#, "")],
    );
    assert_found("labels-3.3.2", &[(r#"<button type="submit">"#, "<button>")]);
}

#[test]
fn links_that_lead_nowhere_or_say_nothing_are_found() {
    let link = r#"<a href="/en/places/1">"#;
    assert_found("link-purpose-2.4.4", &[(link, "<a>")]);
    assert_found("link-purpose-2.4.4", &[(link, r##"<a href="#">"##)]);
    assert_found(
        "link-purpose-2.4.4",
        &[(link, r#"<a href="javascript:void(0)">"#)],
    );
    assert_found(
        "link-purpose-2.4.4",
        &[(link, r#"<a href="/en/places/1" target="_blank">"#)],
    );
    assert_found(
        "link-purpose-2.4.4",
        &[(r#"rel="external noreferrer""#, r#"rel="external""#)],
    );
    assert_found(
        "nothing-empty",
        &[(r#"<span lang="ja">中央公園トイレ</span>"#, "")],
    );
}

#[test]
fn scripts_and_styles_inside_a_page_are_found() {
    assert_found(
        "no-inline-code",
        &[("<footer>", "<footer><script>1</script>")],
    );
    assert_found(
        "no-inline-code",
        &[("</head>", "<style>p { color: red }</style></head>")],
    );
    assert_found(
        "no-inline-code",
        &[("<p>satorom</p>", r#"<p style="color: red">satorom</p>"#)],
    );
    assert_found(
        "no-inline-code",
        &[(
            r#"<button type="submit">"#,
            r#"<button type="submit" onclick="go()">"#,
        )],
    );
    assert_found(
        "no-inline-code",
        &[(
            "</head>",
            r#"<meta http-equiv="refresh" content="5"></head>"#,
        )],
    );
}

#[test]
fn images_without_text_are_found() {
    assert_found(
        "text-alternatives-1.1.1",
        &[("<p>satorom</p>", r#"<p>satorom <img src="/x.png"></p>"#)],
    );
}

#[test]
fn lists_that_are_not_lists_are_found() {
    assert_found(
        "lists-1.3.1",
        &[(
            "<footer><p>satorom</p>",
            "<footer><div><li>satorom</li></div>",
        )],
    );
    assert_found(
        "lists-1.3.1",
        &[(
            r#"<ul role="list"><li>"#,
            r#"<ul role="list"><p>Stray</p><li>"#,
        )],
    );
    assert_found("lists-1.3.1", &[("<dl><div>", "<dl><p>Stray</p><div>")]);
    assert_found(
        "lists-1.3.1",
        &[(
            "<div><dt>Kind</dt><dd>Public toilet</dd></div>",
            "<div><dt>Kind</dt></div>",
        )],
    );
    assert_found(
        "lists-1.3.1",
        &[(
            "<footer><p>satorom</p>",
            "<footer><div><dt>satorom</dt></div>",
        )],
    );
}

#[test]
fn text_in_another_language_that_does_not_say_so_is_found() {
    assert_found(
        "language-of-parts-3.1.2",
        &[(
            r#"<span lang="ja">中央公園トイレ</span>"#,
            "<span>中央公園トイレ</span>",
        )],
    );
    assert_found(
        "language-of-parts-3.1.2",
        &[(r#" lang="ja">見本市"#, ">見本市")],
    );
    assert_found(
        "language-of-parts-3.1.2",
        &[(r#"lang="ja" hreflang="ja""#, r#"lang="jp" hreflang="ja""#)],
    );
    assert_found(
        "language-of-parts-3.1.2",
        &[(r#"hreflang="ja""#, r#"hreflang="japanese""#)],
    );
    assert_found(
        "language-of-parts-3.1.2",
        &[(r#"<nav aria-label="Site">"#, r#"<nav aria-label="案内">"#)],
    );
}

#[test]
fn the_title_of_a_page_may_hold_a_japanese_name() {
    // A title cannot carry markup, so there is nothing to mark it with.
    let page = broken(&[(
        "<title>Places | satorom</title>",
        "<title>中央公園トイレ | satorom</title>",
    )]);
    assert_eq!(audit(&page, "en"), []);
}

#[test]
fn aria_that_has_not_been_thought_about_is_found() {
    let check = "name-role-value-4.1.2";
    assert_found(
        check,
        &[(
            r#"<nav aria-label="Site">"#,
            r#"<nav aria-label="Site" aria-expanded="false">"#,
        )],
    );
    assert_found(check, &[("<section>", r#"<section role="search">"#)]);
    assert_found(
        check,
        &[(r#"aria-current="page""#, r#"aria-current="yes""#)],
    );
    assert_found(
        check,
        &[(r#"<main id="main">"#, r#"<main id="main" tabindex="-1">"#)],
    );
}

#[test]
fn dates_that_machines_cannot_read_are_found() {
    assert_found(
        "dates-1.3.1",
        &[(r#"datetime="2026-11-27""#, r#"datetime="27 November""#)],
    );
    assert_found(
        "dates-1.3.1",
        &[(r#"<time datetime="2026-11-27">"#, "<time>")],
    );
}

#[test]
fn readings_without_their_frame_are_found() {
    let reading = r#"<p lang="ja"><ruby>場所<rt>ばしょ</rt></ruby></p>"#;
    assert_found("ruby", &[("<p>satorom</p>", reading)]);
    assert_found(
        "ruby",
        &[("<p>satorom</p>", r#"<p lang="ja"><rt>ばしょ</rt></p>"#)],
    );
    // With its brackets for browsers without ruby, a reading is in order.
    let framed = r#"<p lang="ja"><ruby>場所<rp>（</rp><rt>ばしょ</rt><rp>）</rp></ruby></p>"#;
    assert_eq!(audit(&broken(&[("<p>satorom</p>", framed)]), "en"), []);
}

#[test]
fn elements_that_say_nothing_are_found() {
    assert_found("nothing-empty", &[("<h2>Results</h2>", "<h2> </h2>")]);
    assert_found("nothing-empty", &[("<dd>Public toilet</dd>", "<dd></dd>")]);
    assert_found(
        "nothing-empty",
        &[(
            "<option value=\"\">All areas</option>",
            "<option value=\"\"></option>",
        )],
    );
}

#[test]
fn words_that_no_catalog_has_are_found() {
    assert_found("words", &[("<h1>Places</h1>", "<h1>⟦places-title⟧</h1>")]);
}

#[test]
fn things_that_happen_unasked_are_found() {
    assert_found(
        "on-focus-3.2.1",
        &[(
            r#"<select id="area" name="area">"#,
            r#"<select id="area" name="area" autofocus>"#,
        )],
    );
}

#[test]
fn japanese_is_told_by_its_script() {
    for character in ['あ', 'ア', '漢', '々', '、', '。', '「', 'ｱ', '（'] {
        assert!(is_japanese(character), "{character:?}");
    }
    for character in ['a', '1', ' ', '\u{3000}', '“', '—', 'é', '⟦'] {
        assert!(!is_japanese(character), "{character:?}");
    }
}

#[test]
fn a_page_that_does_not_link_to_the_sources_in_its_language_is_found() {
    let check = "sources-linked-FR-109";
    let link = r#"<li><a href="/en/sources">Data sources</a></li>"#;
    assert_found(check, &[(link, "")]);
    // The page in another language is not the page of this one.
    assert_found(check, &[(r#"href="/en/sources""#, r#"href="/ja/sources""#)]);
    // Easy Japanese has sources of its own, also though it is announced as
    // Japanese.
    let easy = [
        (r#"<html lang="en">"#, r#"<html lang="ja" class="easy">"#),
        (r#"href="/en/sources""#, r#"href="/ja-simple/sources""#),
    ];
    assert_eq!(audit(&broken(&easy), "ja"), []);
    let japanese = [
        (r#"<html lang="en">"#, r#"<html lang="ja" class="easy">"#),
        (r#"href="/en/sources""#, r#"href="/ja/sources""#),
    ];
    assert!(checks(&audit(&broken(&japanese), "ja")).contains(&check));
}

#[test]
fn an_element_that_makes_a_browser_connect_elsewhere_is_found() {
    let check = "nothing-from-elsewhere-QR-P2";
    let stylesheet = r#"<link rel="stylesheet" href="/assets/site.css">"#;
    for element in [
        r#"<link rel="preconnect" href="https://third.example">"#,
        r#"<link rel="dns-prefetch" href="//third.example">"#,
        r#"<link rel="preload" href="/assets/site.css" as="style">"#,
        r#"<link rel="stylesheet" href="https://third.example/a.css">"#,
        r#"<link rel="stylesheet preconnect" href="/assets/site.css">"#,
        r#"<link rel="icon" href="//third.example/i.png">"#,
        r#"<link href="/assets/site.css">"#,
    ] {
        assert_found(check, &[(stylesheet, &format!("{stylesheet}{element}"))]);
    }
    for element in [
        r#"<img src="https://third.example/p.png" alt="A">"#,
        r#"<img src=" HTTP://third.example/p.png" alt="A">"#,
        r#"<img src="//third.example/p.png" alt="A">"#,
        r#"<img src="\\third.example\p.png" alt="A">"#,
        r#"<img src="/a.png" srcset="/a.png 1x, https://third.example/p.png 2x" alt="A">"#,
        r#"<video poster="https://third.example/p.png"></video>"#,
        r#"<a href="/en/" ping="https://third.example/">satorom</a>"#,
    ] {
        let footer = format!("<footer><p>satorom</p>{element}");
        assert_found(check, &[("<footer><p>satorom</p>", &footer)]);
    }
    assert_found(
        check,
        &[(
            r#"action="/en/places""#,
            r#"action="https://third.example/""#,
        )],
    );
    assert_found(
        check,
        &[(
            r#"<button type="submit">"#,
            r#"<button type="submit" formaction="https://third.example/">"#,
        )],
    );
    // The site's own stylesheet, its icon and its own images are in order.
    let own = format!("{stylesheet}<link rel=\"icon\" href=\"/assets/icon.png\">");
    let image = r#"<footer><p>satorom</p><img src="/a.png" srcset="/a.png 1x, /b.png 2x" alt="A">"#;
    let page = broken(&[(stylesheet, &own), ("<footer><p>satorom</p>", image)]);
    assert_eq!(audit(&page, "en"), []);
}
