//! Checks that a page is built the way assistive technology needs it.
//!
//! The checks read the HTML of a page as text, without a browser. They find
//! what can be found in markup: structure, names, references, languages.
//! They cannot see a page, hear it or use it, and so they do not replace
//! tests with a browser, with assistive technology and with people. What
//! they do is keep a page that once was right from going wrong unnoticed.
//!
//! Each check has a name. Where a success criterion of WCAG 2.2 (and with it
//! of JIS X 8341-3:2016, up to WCAG 2.0) is behind a check, the name of the
//! check says which.

use std::collections::{BTreeMap, BTreeSet};

use scraper::{ElementRef, Html, Node, Selector};

use crate::locale::Locale;
use crate::messages::{MISSING_CLOSE, MISSING_OPEN};
use crate::route::Route;
use crate::ruby::is_kanji;

#[cfg(test)]
mod tests;

/// Something that a check found wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Finding {
    /// The name of the check.
    pub(crate) check: &'static str,
    /// What exactly is wrong.
    pub(crate) detail: String,
}

/// Runs every check on a page that is meant to be in the given language
/// (the value of `lang` of the page).
pub(crate) fn audit(html: &str, lang: &str) -> Vec<Finding> {
    let page = Page {
        document: Html::parse_document(html),
        lang,
        findings: Vec::new(),
    };
    page.run()
}

struct Page<'a> {
    document: Html,
    lang: &'a str,
    findings: Vec<Finding>,
}

/// The elements that hold form values and need a label.
const CONTROLS: &str = "input:not([type=hidden]):not([type=submit]):not([type=button])\
    :not([type=reset]):not([type=image]), select, textarea";

/// The elements that must never be without text.
const NEVER_EMPTY: &str = "title, h1, h2, h3, h4, h5, h6, p, li, dt, dd, a, button, label, \
    legend, option, rt, th, td, caption, figcaption, summary";

/// The ARIA attributes that the site uses. Any other is a mistake until it
/// has been thought about and added here.
const KNOWN_ARIA: [&str; 4] = [
    "aria-current",
    "aria-describedby",
    "aria-label",
    "aria-labelledby",
];

/// The roles that the site sets by hand, with the elements that may carry them.
const KNOWN_ROLES: [(&str, &[&str]); 2] = [("list", &["ul", "ol"]), ("search", &["form"])];

impl Page<'_> {
    fn run(mut self) -> Vec<Finding> {
        self.parses_cleanly();
        self.has_a_language();
        self.has_a_title();
        self.can_be_zoomed();
        self.has_ordered_headings();
        self.has_landmarks();
        self.starts_with_a_skip_link();
        self.has_unique_ids_and_live_references();
        self.labels_its_controls();
        self.names_its_links();
        self.runs_no_code();
        self.loads_nothing_from_elsewhere();
        self.links_to_the_sources();
        self.describes_its_images();
        self.nests_lists_properly();
        self.marks_other_languages();
        self.uses_known_aria();
        self.writes_dates_for_machines();
        self.annotates_readings_properly();
        self.leaves_nothing_empty();
        self.lacks_no_words();
        self.does_nothing_unasked();
        self.findings
    }

    fn fail(&mut self, check: &'static str, detail: impl Into<String>) {
        self.findings.push(Finding {
            check,
            detail: detail.into(),
        });
    }

    fn select(&self, css: &str) -> Vec<ElementRef<'_>> {
        // The selectors are written in this file; a wrong one is a bug here.
        let selector = Selector::parse(css).expect("a valid selector");
        self.document.select(&selector).collect()
    }

    fn ids(&self) -> BTreeMap<String, usize> {
        let mut ids = BTreeMap::new();
        for element in self.select("[id]") {
            *ids.entry(element.attr("id").unwrap_or_default().to_owned())
                .or_insert(0) += 1;
        }
        ids
    }

    /// The parser met nothing that it had to repair (4.1.1 in WCAG 2.0).
    fn parses_cleanly(&mut self) {
        let errors: Vec<String> = self
            .document
            .errors
            .iter()
            .map(ToString::to_string)
            .collect();
        for error in errors {
            self.fail("parsing-4.1.1", error);
        }
    }

    /// The page says in which language it is written (3.1.1).
    fn has_a_language(&mut self) {
        let found = self
            .select("html")
            .first()
            .and_then(|html| html.attr("lang"))
            .map(str::to_owned);
        if found.as_deref() != Some(self.lang) {
            self.fail(
                "language-of-page-3.1.1",
                format!("lang is {found:?}, not {:?}", self.lang),
            );
        }
    }

    /// The page has one title, and it says something (2.4.2).
    fn has_a_title(&mut self) {
        let titles = self.select("head > title");
        if titles.len() != 1 {
            self.fail("page-titled-2.4.2", format!("{} titles", titles.len()));
        }
    }

    /// The page fits the width of any screen and does not stop a visitor
    /// from enlarging it (1.4.4, 1.4.10).
    fn can_be_zoomed(&mut self) {
        let viewports = self.select("meta[name=viewport]");
        let content = viewports
            .first()
            .and_then(|meta| meta.attr("content"))
            .unwrap_or_default();
        let content = content.replace(' ', "").to_ascii_lowercase();
        if viewports.len() != 1 || !content.contains("width=device-width") {
            self.fail(
                "resize-text-1.4.4",
                "no viewport that follows the width of the device",
            );
        }
        if content.contains("user-scalable") || content.contains("maximum-scale") {
            self.fail("resize-text-1.4.4", "the viewport limits zooming");
        }
    }

    /// One first-level heading, at the start; no level is skipped on the way
    /// down (1.3.1, 2.4.6).
    fn has_ordered_headings(&mut self) {
        let levels: Vec<u32> = self
            .select("h1, h2, h3, h4, h5, h6")
            .iter()
            .filter_map(|heading| heading.value().name().strip_prefix('h')?.parse().ok())
            .collect();
        if levels.iter().filter(|level| **level == 1).count() != 1 {
            self.fail("headings-1.3.1", format!("not exactly one h1: {levels:?}"));
        }
        if levels.first() != Some(&1) {
            self.fail(
                "headings-1.3.1",
                format!("the first heading is not the h1: {levels:?}"),
            );
        }
        if levels.windows(2).any(|pair| pair[1] > pair[0] + 1) {
            self.fail(
                "headings-1.3.1",
                format!("a heading level is skipped: {levels:?}"),
            );
        }
        if self.select("main h1").len() != 1 {
            self.fail("headings-1.3.1", "the h1 is not in the main content");
        }
    }

    /// One header, one main content, one footer, and nothing outside them
    /// but the skip link. Every navigation has a name of its own, and so has
    /// every other region that is announced (1.3.1, 2.4.1).
    fn has_landmarks(&mut self) {
        for (css, name) in [
            ("body > header", "header"),
            ("body > main", "main"),
            ("body > footer", "footer"),
        ] {
            let found = self.select(css).len();
            if found != 1 {
                self.fail(
                    "landmarks-1.3.1",
                    format!("{found} {name} elements at the top of the page"),
                );
            }
        }
        if self.select("main").len() != 1 {
            self.fail("landmarks-1.3.1", "more than one main element");
        }
        let stray: Vec<String> = self
            .select("body > *")
            .iter()
            .filter(|child| !matches!(child.value().name(), "header" | "main" | "footer"))
            .filter(|child| !(child.value().name() == "a" && is_fragment_link(child)))
            .map(|child| child.value().name().to_owned())
            .collect();
        for name in stray {
            self.fail(
                "landmarks-1.3.1",
                format!("a {name} element lies outside every landmark"),
            );
        }

        let ids = self.ids();
        let mut names = BTreeSet::new();
        let mut unnamed = 0_u32;
        let mut repeated = Vec::new();
        for region in self.select(
            "nav, form[role=search], [role=region], section[aria-label], section[aria-labelledby]",
        ) {
            match accessible_name(&self.document, &ids, &region) {
                Some(name) => {
                    if !names.insert((region.value().name().to_owned(), name.clone())) {
                        repeated.push(name);
                    }
                }
                None => unnamed += 1,
            }
        }
        if unnamed > 0 {
            self.fail(
                "landmarks-1.3.1",
                format!("{unnamed} announced regions have no name"),
            );
        }
        for name in repeated {
            self.fail(
                "landmarks-1.3.1",
                format!("two regions of one kind are both named {name:?}"),
            );
        }
    }

    /// The first link of the page leads past the header, to the main content
    /// (2.4.1).
    fn starts_with_a_skip_link(&mut self) {
        let target = self
            .select("body a[href]")
            .first()
            .and_then(|link| link.attr("href"))
            .and_then(|href| href.strip_prefix('#'))
            .map(str::to_owned);
        let leads_to_main = target.as_deref().is_some_and(|id| {
            self.select("main").first().and_then(|main| main.attr("id")) == Some(id)
        });
        if !leads_to_main {
            self.fail(
                "bypass-blocks-2.4.1",
                format!("the first link leads to {target:?}, not to main"),
            );
        }
    }

    /// No name is given twice, and whatever refers to a name finds it
    /// (4.1.1 in WCAG 2.0, 1.3.1).
    fn has_unique_ids_and_live_references(&mut self) {
        let ids = self.ids();
        let twice: Vec<String> = ids
            .iter()
            .filter(|(_, count)| **count > 1)
            .map(|(id, _)| id.clone())
            .collect();
        for id in twice {
            self.fail(
                "unique-ids-4.1.1",
                format!("the id {id:?} is used more than once"),
            );
        }
        if ids
            .keys()
            .any(|id| id.is_empty() || id.contains(char::is_whitespace))
        {
            self.fail("unique-ids-4.1.1", "an id is empty or contains a space");
        }

        let mut dangling = Vec::new();
        for attribute in ["for", "aria-labelledby", "aria-describedby"] {
            for element in self.select(&format!("[{attribute}]")) {
                let value = element.attr(attribute).unwrap_or_default();
                if value.trim().is_empty() {
                    dangling.push(format!("{attribute} is empty"));
                }
                for id in value.split_whitespace().filter(|id| !ids.contains_key(*id)) {
                    dangling.push(format!("{attribute}={id:?} names nothing"));
                }
            }
        }
        for link in self.select("a[href^='#']") {
            let id = link
                .attr("href")
                .unwrap_or_default()
                .trim_start_matches('#');
            if !ids.contains_key(id) {
                dangling.push(format!("href=\"#{id}\" leads nowhere"));
            }
        }
        for detail in dangling {
            self.fail("references-1.3.1", detail);
        }
    }

    /// Every form control has a visible label that is tied to it, every
    /// group of controls has a legend, and every button says what it does
    /// (1.3.1, 3.3.2, 4.1.2).
    fn labels_its_controls(&mut self) {
        let mut problems = Vec::new();
        for control in self.select(CONTROLS) {
            let what = describe(&control);
            let Some(id) = control.attr("id") else {
                problems.push(format!("{what} has no id, so no label can be tied to it"));
                continue;
            };
            let labels = self.select(&format!("label[for='{id}']"));
            match labels.as_slice() {
                [label] if !text_of(label).is_empty() => {}
                [_] => problems.push(format!("the label of {what} is empty")),
                [] => problems.push(format!("{what} has no label")),
                _ => problems.push(format!("{what} has more than one label")),
            }
            let grouped = matches!(control.attr("type"), Some("checkbox" | "radio"));
            if grouped && !has_ancestor(&control, "fieldset") {
                problems.push(format!("{what} is not in a fieldset"));
            }
        }
        for fieldset in self.select("fieldset") {
            let first = fieldset.child_elements().next();
            let has_legend = first.is_some_and(|child| {
                child.value().name() == "legend" && !text_of(&child).is_empty()
            });
            if !has_legend {
                problems.push("a fieldset does not start with a legend".to_owned());
            }
        }
        for label in self.select("label") {
            if label.attr("for").is_none() {
                problems.push(format!(
                    "the label {:?} is tied to nothing",
                    text_of(&label)
                ));
            }
        }
        for form in self.select("form") {
            let submits = form
                .select(
                    &Selector::parse("button[type=submit], input[type=submit]")
                        .expect("a valid selector"),
                )
                .count();
            if submits == 0 {
                problems.push("a form has no button to send it".to_owned());
            }
            if form
                .attr("method")
                .is_some_and(|method| !method.eq_ignore_ascii_case("get"))
                && form.attr("action").is_none()
            {
                problems.push("a form that changes something has no action".to_owned());
            }
        }
        for button in self.select("button") {
            if button.attr("type").is_none() {
                problems.push(format!(
                    "the button {:?} does not say its type",
                    text_of(&button)
                ));
            }
        }
        for detail in problems {
            self.fail("labels-3.3.2", detail);
        }
    }

    /// Every link leads somewhere and says where (2.4.4, 4.1.2).
    fn names_its_links(&mut self) {
        let mut problems = Vec::new();
        for link in self.select("a") {
            let name = text_of(&link);
            match link.attr("href") {
                None => problems.push(format!("the link {name:?} has no address")),
                Some(href) if href.trim().is_empty() || href == "#" => {
                    problems.push(format!("the link {name:?} leads nowhere"));
                }
                Some(href)
                    if href
                        .to_ascii_lowercase()
                        .trim_start()
                        .starts_with("javascript:") =>
                {
                    problems.push(format!("the link {name:?} runs a script"));
                }
                Some(_) => {}
            }
            if link.attr("target").is_some() {
                // A new window comes unasked, and it breaks the way back (3.2.5).
                problems.push(format!("the link {name:?} opens another window"));
            }
            let external = link
                .attr("href")
                .is_some_and(|href| href.starts_with("http"));
            let quiet = link
                .attr("rel")
                .is_some_and(|rel| rel.split_whitespace().any(|word| word == "noreferrer"));
            if external && !quiet {
                problems.push(format!(
                    "the link {name:?} leaves the site and tells where from"
                ));
            }
        }
        for detail in problems {
            self.fail("link-purpose-2.4.4", detail);
        }
    }

    /// The page carries no script and no style of its own: the policy that
    /// the server sends would refuse them, and the page must work without.
    fn runs_no_code(&mut self) {
        let mut problems = Vec::new();
        for element in self.select("script, style, iframe, object, embed, base, meta[http-equiv]") {
            problems.push(format!("a {} element", describe(&element)));
        }
        for element in self.select("*") {
            for (name, _) in element.value().attrs() {
                if name == "style" || name.starts_with("on") {
                    problems.push(format!("{} has the attribute {name}", describe(&element)));
                }
            }
        }
        for detail in problems {
            self.fail("no-inline-code", detail);
        }
    }

    /// Nothing makes a browser connect to another host unasked: a visitor's
    /// address is told to nobody else (QR-P2). A link that a person follows
    /// is another matter.
    fn loads_nothing_from_elsewhere(&mut self) {
        let mut problems = Vec::new();
        for link in self.select("link") {
            // The page needs its stylesheet and may name its icon. Every
            // other kind of link is refused until it has been thought about.
            let known = matches!(link.attr("rel"), Some("stylesheet" | "icon"));
            if !known || link.attr("href").is_none_or(is_elsewhere) {
                problems.push(format!(
                    "a link with rel {:?} to {:?}",
                    link.attr("rel"),
                    link.attr("href")
                ));
            }
        }
        for element in self.select("*") {
            for (name, value) in element.value().attrs() {
                let elsewhere = match name {
                    "src" | "action" | "formaction" | "poster" => is_elsewhere(value),
                    "srcset" => value
                        .split(',')
                        .filter_map(|candidate| candidate.split_ascii_whitespace().next())
                        .any(is_elsewhere),
                    "ping" => true,
                    _ => false,
                };
                if elsewhere {
                    problems.push(format!("{} has {name}={value:?}", describe(&element)));
                }
            }
        }
        for detail in problems {
            self.fail("nothing-from-elsewhere-QR-P2", detail);
        }
    }

    /// Every page links to the page of the sources in its own language
    /// (FR-109).
    fn links_to_the_sources(&mut self) {
        let easy = self.select("html.easy").first().is_some();
        let locale = match self.lang {
            "en" => Locale::En,
            _ if easy => Locale::JaSimple,
            _ => Locale::Ja,
        };
        let address = Route::Sources.path(locale);
        let linked = self
            .select("a")
            .iter()
            .any(|link| link.attr("href") == Some(address.as_str()));
        if !linked {
            self.fail("sources-linked-FR-109", format!("no link to {address:?}"));
        }
    }

    /// Every image says in words what it shows (1.1.1).
    fn describes_its_images(&mut self) {
        let silent = self.select("img:not([alt]), svg:not([aria-label]):not([aria-hidden]), input[type=image]:not([alt])").len();
        if silent > 0 {
            self.fail(
                "text-alternatives-1.1.1",
                format!("{silent} images have no text"),
            );
        }
    }

    /// Lists are lists: items lie in a list, and names and values in pairs
    /// (1.3.1).
    fn nests_lists_properly(&mut self) {
        let mut problems = Vec::new();
        for item in self.select("li") {
            if !parent_is(&item, &["ul", "ol", "menu"]) {
                problems.push("an li lies outside a list".to_owned());
            }
        }
        for list in self.select("ul, ol") {
            if list
                .child_elements()
                .any(|child| child.value().name() != "li")
            {
                problems.push("a list has a child that is not an item".to_owned());
            }
            if list.child_elements().next().is_none() {
                problems.push("a list has no items".to_owned());
            }
        }
        for list in self.select("dl") {
            for child in list.child_elements() {
                match child.value().name() {
                    "dt" | "dd" => {}
                    "div" => {
                        let names: Vec<&str> = child
                            .child_elements()
                            .map(|part| part.value().name())
                            .collect();
                        let paired = names.first() == Some(&"dt")
                            && names.last() == Some(&"dd")
                            && names.iter().all(|name| matches!(*name, "dt" | "dd"));
                        if !paired {
                            problems.push(format!(
                                "a group in a dl is not names then values: {names:?}"
                            ));
                        }
                    }
                    other => problems.push(format!("a dl has a {other} as a child")),
                }
            }
            if list.child_elements().next().is_none() {
                problems.push("a dl is empty".to_owned());
            }
        }
        for part in self.select("dt, dd") {
            let in_group = parent_is(&part, &["div"])
                && part
                    .parent()
                    .and_then(ElementRef::wrap)
                    .is_some_and(|group| parent_is(&group, &["dl"]));
            if !parent_is(&part, &["dl"]) && !in_group {
                problems.push(format!("a {} lies outside a dl", part.value().name()));
            }
        }
        for detail in problems {
            self.fail("lists-1.3.1", detail);
        }
    }

    /// Text in another language than the page says so, wherever markup can
    /// say it (3.1.2). On a page that is not in Japanese, Japanese text is
    /// found by its script. The title of a page cannot carry markup and is
    /// left out.
    fn marks_other_languages(&mut self) {
        let mut problems = Vec::new();
        for element in self.select("[lang], [hreflang]") {
            let lang = element.attr("lang");
            if lang.is_some_and(|lang| !matches!(lang, "ja" | "en")) {
                problems.push(format!(
                    "{} has an unknown lang {lang:?}",
                    describe(&element)
                ));
            }
            let target = element.attr("hreflang");
            if target.is_some_and(|tag| Locale::from_tag(tag).is_none()) {
                problems.push(format!(
                    "{} has an unknown hreflang {target:?}",
                    describe(&element)
                ));
            }
        }
        if self.lang != "ja" {
            for node in self.document.tree.nodes() {
                let Node::Text(text) = node.value() else {
                    continue;
                };
                if !text.chars().any(is_japanese) {
                    continue;
                }
                let home = node
                    .ancestors()
                    .filter_map(ElementRef::wrap)
                    .collect::<Vec<_>>();
                if home
                    .first()
                    .is_some_and(|parent| parent.value().name() == "title")
                {
                    continue;
                }
                let lang = home.iter().find_map(|element| element.attr("lang"));
                if lang != Some("ja") {
                    problems.push(format!(
                        "Japanese text is not marked as Japanese: {:?}",
                        &**text
                    ));
                }
            }
            for element in self.select("[aria-label], [title], [alt], [placeholder]") {
                let spoken = ["aria-label", "title", "alt", "placeholder"]
                    .into_iter()
                    .filter_map(|name| element.attr(name))
                    .any(|value| value.chars().any(is_japanese));
                if spoken {
                    problems.push(format!(
                        "{} has Japanese text in an attribute",
                        describe(&element)
                    ));
                }
            }
        }
        for detail in problems {
            self.fail("language-of-parts-3.1.2", detail);
        }
    }

    /// ARIA is used sparingly, and only in ways that have been thought about
    /// (4.1.2).
    fn uses_known_aria(&mut self) {
        let mut problems = Vec::new();
        for element in self.select("*") {
            let what = describe(&element);
            for (name, value) in element.value().attrs() {
                if name.starts_with("aria-") && !KNOWN_ARIA.contains(&name) {
                    problems.push(format!("{what} has the unexpected attribute {name}"));
                }
                if name == "aria-current" && !matches!(value, "page" | "true") {
                    problems.push(format!("{what} has aria-current={value:?}"));
                }
                if name == "aria-label" && value.trim().is_empty() {
                    problems.push(format!("{what} has an empty aria-label"));
                }
                if name == "tabindex" {
                    problems.push(format!("{what} changes the order of focus with tabindex"));
                }
                if name == "role" {
                    let fits = KNOWN_ROLES.iter().any(|(role, elements)| {
                        *role == value && elements.contains(&element.value().name())
                    });
                    if !fits {
                        problems.push(format!("{what} has the unexpected role {value:?}"));
                    }
                }
            }
        }
        for detail in problems {
            self.fail("name-role-value-4.1.2", detail);
        }
    }

    /// A date is written for machines as well as for people (1.3.1).
    fn writes_dates_for_machines(&mut self) {
        let mut problems = Vec::new();
        for time in self.select("time") {
            let value = time.attr("datetime").unwrap_or_default();
            let bytes = value.as_bytes();
            let dated = bytes.len() == 10
                && bytes.iter().enumerate().all(|(index, byte)| match index {
                    4 | 7 => *byte == b'-',
                    _ => byte.is_ascii_digit(),
                });
            if !dated {
                problems.push(format!("a time element has datetime={value:?}"));
            }
        }
        for detail in problems {
            self.fail("dates-1.3.1", detail);
        }
    }

    /// A reading sits in a `ruby` element with one base and one reading, and
    /// with brackets for where `ruby` is not supported.
    fn annotates_readings_properly(&mut self) {
        let mut problems = Vec::new();
        for ruby in self.select("ruby") {
            let parts: Vec<&str> = ruby
                .child_elements()
                .map(|part| part.value().name())
                .collect();
            if parts != ["rp", "rt", "rp"] {
                problems.push(format!("a ruby element has the parts {parts:?}"));
            }
        }
        for part in self.select("rt, rp") {
            if !parent_is(&part, &["ruby"]) {
                problems.push(format!("an {} lies outside ruby", part.value().name()));
            }
        }
        for detail in problems {
            self.fail("ruby", detail);
        }
    }

    /// Nothing that should say something is empty: an empty heading, link or
    /// list item is announced and says nothing.
    fn leaves_nothing_empty(&mut self) {
        let empty: Vec<String> = self
            .select(NEVER_EMPTY)
            .iter()
            .filter(|element| text_of(element).is_empty())
            .map(describe)
            .collect();
        for what in empty {
            self.fail("nothing-empty", format!("{what} is empty"));
        }
    }

    /// Every word of the interface was found in the catalog.
    fn lacks_no_words(&mut self) {
        let html = self.document.html();
        if html.contains(MISSING_OPEN) || html.contains(MISSING_CLOSE) {
            let around: String = html
                .split(MISSING_OPEN)
                .skip(1)
                .filter_map(|rest| rest.split(MISSING_CLOSE).next())
                .collect::<Vec<_>>()
                .join(", ");
            self.fail("words", format!("messages are missing: {around}"));
        }
    }

    /// The page does nothing that the visitor did not ask for: it does not
    /// move the focus, start anything or reload (2.2.1, 3.2.1, 3.2.5).
    fn does_nothing_unasked(&mut self) {
        let unasked = self
            .select("[autofocus], audio, video, marquee, blink, dialog[open]")
            .len();
        if unasked > 0 {
            self.fail(
                "on-focus-3.2.1",
                format!("{unasked} elements act on their own"),
            );
        }
    }
}

/// The text of an element as a visitor reads it, without the space around it.
fn text_of(element: &ElementRef<'_>) -> String {
    element.text().collect::<String>().trim().to_owned()
}

/// An element in a few words, for a finding.
fn describe(element: &ElementRef<'_>) -> String {
    let name = element.value().name();
    match (element.attr("id"), element.attr("name")) {
        (Some(id), _) => format!("<{name} id={id:?}>"),
        (None, Some(field)) => format!("<{name} name={field:?}>"),
        (None, None) => format!(
            "<{name}> {:?}",
            text_of(element).chars().take(40).collect::<String>()
        ),
    }
}

fn parent_is(element: &ElementRef<'_>, names: &[&str]) -> bool {
    element
        .parent()
        .and_then(ElementRef::wrap)
        .is_some_and(|parent| names.contains(&parent.value().name()))
}

fn has_ancestor(element: &ElementRef<'_>, name: &str) -> bool {
    element
        .ancestors()
        .filter_map(ElementRef::wrap)
        .any(|ancestor| ancestor.value().name() == name)
}

fn is_fragment_link(element: &ElementRef<'_>) -> bool {
    element
        .attr("href")
        .is_some_and(|href| href.starts_with('#'))
}

/// The name under which a region is announced, when it has one.
fn accessible_name(
    document: &Html,
    ids: &BTreeMap<String, usize>,
    region: &ElementRef<'_>,
) -> Option<String> {
    if let Some(label) = region.attr("aria-label") {
        return Some(label.trim().to_owned()).filter(|label| !label.is_empty());
    }
    let id = region.attr("aria-labelledby")?;
    if !ids.contains_key(id) {
        return None;
    }
    let selector = Selector::parse(&format!("[id='{id}']")).ok()?;
    let name = text_of(&document.select(&selector).next()?);
    Some(name).filter(|name| !name.is_empty())
}

/// Whether an address in a page leads to another host, or says which host:
/// it names a scheme, or it starts where a host is named. A browser drops
/// tabs and line breaks in an address and reads `\\` as `/`.
fn is_elsewhere(address: &str) -> bool {
    let address: String = address
        .chars()
        .filter(|character| !matches!(character, '\t' | '\n' | '\r'))
        .map(|character| if character == '\\' { '/' } else { character })
        .collect();
    let address = address.trim_matches(|character| character <= ' ');
    let has_scheme = address.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|first: char| first.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    });
    has_scheme || address.starts_with("//")
}

/// Whether a character belongs to the Japanese script: kana, kanji or the
/// punctuation that goes with them.
pub(crate) fn is_japanese(character: char) -> bool {
    is_kanji(character)
        || matches!(
            character,
            '\u{3001}'..='\u{303F}'    // punctuation, without the wide space
            | '\u{3040}'..='\u{30FF}'  // hiragana and katakana
            | '\u{FF00}'..='\u{FFEF}'  // wide and narrow forms
        )
}
