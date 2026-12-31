//! The site as a visitor meets it: every page is asked for through the
//! router, in every language, and what comes back is read as HTML.

use std::collections::BTreeSet;
use std::future::{Future, ready};
use std::io;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::header::{
    ACCEPT_LANGUAGE, AsHeaderName, CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY,
};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use satorom_domain::area::{Area, LocalGovernmentCode};
use satorom_domain::catalog::{
    AreaCount, Catalog, CatalogError, MemoryCatalog, PlaceDetail, PlacePage, PlaceQuery,
    PlaceSummary, SourceListing,
};
use satorom_domain::condition::{Agreement, Condition, Difference, Standing};
use satorom_domain::geo::LonLat;
use satorom_domain::observation::Method as Establishing;
use satorom_domain::place::{Address, PlaceId, PlaceName, Whereabouts};
use satorom_domain::provenance::{Source, SourceFacts, SourceKind};
use satorom_domain::publication::{PublishedCondition, PublishedPlace};
use satorom_domain::value::AttributeValue;
use satorom_domain::vocabulary::{AttributeKey, PlaceKindKey, Vocabulary};
use scraper::{Html, Selector};
use time::Date;
use time::macros::{date, datetime};
use tower::ServiceExt;

use super::{Mode, Site, router};
use crate::audit::{Finding, audit};
use crate::clock::Clock;
use crate::locale::Locale;
use crate::logged::{listen, logged};
use crate::ruby::is_kanji;

/// The day on which the tests read the site.
const TODAY: Date = date!(2026 - 12 - 27);

fn vocabulary() -> Vocabulary {
    Vocabulary::builtin().expect("a valid vocabulary")
}

/// The demonstration data: a city with fresh data, a town with old data.
fn demo() -> MemoryCatalog {
    let vocabulary = vocabulary();
    let batches = satorom_import::demo::batches(&vocabulary, TODAY, datetime!(2026-12-27 0:00 UTC))
        .expect("demonstration data that can be read");
    MemoryCatalog::new(&vocabulary, &batches)
}

fn site<C: Catalog>(catalog: C, mode: Mode) -> Router {
    router(Site {
        catalog,
        vocabulary: vocabulary(),
        clock: Clock::Fixed(TODAY),
        mode,
    })
    .expect("a site that can be made")
}

/// What came back for a request.
struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Reply {
    fn header(&self, name: impl AsHeaderName) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    /// The text of every element that a selector finds.
    fn texts(&self, css: &str) -> Vec<String> {
        let document = Html::parse_document(&self.body);
        let selector = Selector::parse(css).expect("a valid selector");
        document
            .select(&selector)
            .map(|element| element.text().collect::<String>().trim().to_owned())
            .collect()
    }

    /// One attribute of every element that a selector finds.
    fn attributes(&self, css: &str, name: &str) -> Vec<String> {
        let document = Html::parse_document(&self.body);
        let selector = Selector::parse(css).expect("a valid selector");
        document
            .select(&selector)
            .filter_map(|element| element.attr(name))
            .map(str::to_owned)
            .collect()
    }

    fn count(&self, css: &str) -> usize {
        self.texts(css).len()
    }
}

async fn send(site: &Router, method: Method, path: &str, language: Option<&str>) -> Reply {
    let mut request = Request::builder().method(method).uri(path);
    if let Some(language) = language {
        request = request.header(ACCEPT_LANGUAGE, language);
    }
    let request = request.body(Body::empty()).expect("a request");
    let response = site.clone().oneshot(request).await.expect("an answer");
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.expect("a body").to_bytes();
    Reply {
        status: parts.status,
        headers: parts.headers,
        body: String::from_utf8(bytes.to_vec()).expect("text"),
    }
}

async fn get(site: &Router, path: &str) -> Reply {
    send(site, Method::GET, path, None).await
}

/// The identifiers of every place of a catalog.
async fn every_place(catalog: &impl Catalog) -> Vec<PlaceId> {
    let mut ids = Vec::new();
    for page in 1.. {
        let query = PlaceQuery {
            page: NonZeroU32::new(page).expect("not zero"),
            ..PlaceQuery::default()
        };
        let found = catalog
            .places(&query)
            .await
            .expect("a catalog that answers");
        if found.places.is_empty() {
            break;
        }
        ids.extend(found.places.iter().map(|place| place.id));
    }
    ids
}

/// Asks for a page, checks its status and runs every check on its HTML.
async fn audited(site: &Router, locale: Locale, path: &str, status: StatusCode) -> Vec<String> {
    let reply = get(site, path).await;
    let mut problems = Vec::new();
    if reply.status != status {
        problems.push(format!(
            "{path}: answered {} and not {status}",
            reply.status
        ));
    }
    if reply.header(CONTENT_TYPE) != Some("text/html; charset=utf-8") {
        problems.push(format!("{path}: is {:?}", reply.header(CONTENT_TYPE)));
    }
    for Finding { check, detail } in audit(&reply.body, locale.html_lang()) {
        problems.push(format!("{path}: {check}: {detail}"));
    }
    problems
}

// ---------------------------------------------------------------------
// Every page, in every language
// ---------------------------------------------------------------------

#[tokio::test]
async fn every_page_of_the_demonstration_passes_every_check_in_every_language() {
    let catalog = demo();
    let places = every_place(&catalog).await;
    assert_eq!(places.len(), 29);
    let site = site(catalog, Mode::Demo);

    let mut problems = Vec::new();
    let mut pages = 0;
    for locale in Locale::ALL {
        let tag = locale.tag();
        let mut paths = vec![
            (format!("/{tag}/"), StatusCode::OK),
            (format!("/{tag}/places"), StatusCode::OK),
            (format!("/{tag}/places?page=2"), StatusCode::OK),
            (format!("/{tag}/places?page=99"), StatusCode::OK),
            (
                format!("/{tag}/places?area=999997&having=toilet.wheelchair_accessible"),
                StatusCode::OK,
            ),
            (format!("/{tag}/places?area=999989"), StatusCode::OK),
            (format!("/{tag}/places?area=131181"), StatusCode::OK),
            (
                format!(
                    "/{tag}/places?having=toilet.wheelchair_accessible\
                     &having=toilet.ostomate_facility&having=toilet.baby_care_facility"
                ),
                StatusCode::OK,
            ),
            (format!("/{tag}/about"), StatusCode::OK),
            (format!("/{tag}/sources"), StatusCode::OK),
            (format!("/{tag}/accessibility"), StatusCode::OK),
            (format!("/{tag}/no-such-page"), StatusCode::NOT_FOUND),
            (format!("/{tag}/places/not-a-place"), StatusCode::NOT_FOUND),
            (
                format!("/{tag}/places/00000000-0000-4000-8000-000000000000"),
                StatusCode::NOT_FOUND,
            ),
            (format!("/{tag}/places?page=0"), StatusCode::BAD_REQUEST),
            (format!("/{tag}/places?area=tokyo"), StatusCode::BAD_REQUEST),
        ];
        paths.extend(
            places
                .iter()
                .map(|id| (format!("/{tag}/places/{id}"), StatusCode::OK)),
        );
        for (path, status) in paths {
            problems.extend(audited(&site, locale, &path, status).await);
            pages += 1;
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(pages, 3 * (16 + 29));
}

#[tokio::test]
async fn a_site_without_any_data_passes_every_check_as_well() {
    let site = site(MemoryCatalog::default(), Mode::Live);
    let mut problems = Vec::new();
    for locale in Locale::ALL {
        for page in [
            "",
            "places",
            "places?having=toilet.ostomate_facility",
            "sources",
        ] {
            let path = format!("/{}/{page}", locale.tag());
            problems.extend(audited(&site, locale, &path, StatusCode::OK).await);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

// ---------------------------------------------------------------------
// A place with everything that can be said about one
// ---------------------------------------------------------------------

/// A catalog with one place whose information is in every state that the
/// site can show: reports that differ, information that is old, and
/// attributes about which nothing is known. The data of the demonstration
/// never gets into these states, because each of its places has one source.
#[derive(Debug, Clone)]
struct Staged {
    detail: PlaceDetail,
    area: Area,
    source: Source,
}

const STAGED_PLACE: &str = "5d0c1e8a-7b6f-4a3e-9c2d-1f0e9d8c7b6a";

fn key(text: &str) -> AttributeKey {
    AttributeKey::new(text).expect("a key")
}

fn staged() -> Staged {
    let area = Area {
        code: LocalGovernmentCode::parse("99999").expect("a code"),
        name: "見本市".to_owned(),
    };
    let source = Source::new(SourceFacts {
        slug: "sample-city-public-toilets",
        kind: SourceKind::PublicDataset,
        title: "公衆トイレ一覧",
        publisher: "見本市",
        license: "CC-BY-4.0",
        attribution: "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成",
        url: Some("https://example.org/opendata/toilets"),
    })
    .expect("a source");
    let disputed = Condition {
        value: AttributeValue::Boolean(true),
        agreement: Agreement::Disputed,
        last_confirmed_on: date!(2026 - 12 - 17),
        fresh_until: date!(2027 - 12 - 17),
        supporting_sources: 2,
        methods: [Establishing::OfficialDataset, Establishing::OnSite].into(),
        differences: vec![
            Difference {
                value: AttributeValue::Boolean(false),
                date: date!(2026 - 12 - 24),
                method: Establishing::OnSite,
                standing: Standing::Current,
            },
            Difference {
                value: AttributeValue::Boolean(false),
                date: date!(2024 - 01 - 15),
                method: Establishing::OfficialDataset,
                standing: Standing::Earlier,
            },
        ],
    };
    let stale = Condition {
        value: AttributeValue::Boolean(false),
        agreement: Agreement::Agreed,
        last_confirmed_on: date!(2025 - 01 - 10),
        fresh_until: date!(2026 - 01 - 10),
        supporting_sources: 1,
        methods: [Establishing::OfficialDataset].into(),
        differences: Vec::new(),
    };
    let counted = Condition {
        value: AttributeValue::Count(2),
        last_confirmed_on: date!(2026 - 12 - 01),
        fresh_until: date!(2027 - 12 - 01),
        ..stale.clone()
    };
    let place = PublishedPlace {
        id: STAGED_PLACE.parse().expect("an id"),
        kind: PlaceKindKey::new("toilet").expect("a key"),
        name: PlaceName::new(
            "中央公園 東トイレ",
            Some("チュウオウコウエン ヒガシトイレ"),
            Some("Central Park East Toilet"),
        )
        .expect("a name"),
        area: Some(area.code.clone()),
        address: Some(Address::new("見本市中央一丁目2番3号").expect("an address")),
        whereabouts: Some(Whereabouts::new("公園の東口を入って右").expect("a description")),
        location: Some(LonLat::new(141.05, 34.05).expect("a position")),
        conditions: vec![
            PublishedCondition {
                attribute: key("toilet.wheelchair_accessible"),
                condition: disputed,
            },
            PublishedCondition {
                attribute: key("toilet.ostomate_facility"),
                condition: stale,
            },
            PublishedCondition {
                attribute: key("toilet.accessible_stall_count"),
                condition: counted,
            },
        ],
        sources: vec![source.id()],
    };
    Staged {
        detail: PlaceDetail {
            place,
            area: Some(area.clone()),
            sources: vec![source.clone()],
        },
        area,
        source,
    }
}

impl Catalog for Staged {
    fn areas(&self) -> impl Future<Output = Result<Vec<AreaCount>, CatalogError>> + Send {
        ready(Ok(vec![AreaCount {
            area: self.area.clone(),
            places: 1,
        }]))
    }

    fn places(
        &self,
        query: &PlaceQuery,
    ) -> impl Future<Output = Result<PlacePage, CatalogError>> + Send {
        let place = &self.detail.place;
        let summary = PlaceSummary {
            id: place.id,
            kind: place.kind.clone(),
            name: place.name.clone(),
            area: Some(self.area.clone()),
            address: place.address.clone(),
            headlines: place.conditions[..2].to_vec(),
        };
        ready(Ok(PlacePage {
            places: vec![summary],
            total: 1,
            page: query.page,
        }))
    }

    fn place(
        &self,
        id: PlaceId,
    ) -> impl Future<Output = Result<Option<PlaceDetail>, CatalogError>> + Send {
        ready(Ok((id == self.detail.place.id).then(|| self.detail.clone())))
    }

    fn sources(&self) -> impl Future<Output = Result<Vec<SourceListing>, CatalogError>> + Send {
        let listing = SourceListing {
            source: self.source.clone(),
            as_of: date!(2026 - 12 - 01),
            places: 1,
        };
        ready(Ok(vec![listing]))
    }
}

#[tokio::test]
async fn a_place_in_every_state_passes_every_check_in_every_language() {
    let site = site(staged(), Mode::Live);
    let mut problems = Vec::new();
    for locale in Locale::ALL {
        for page in ["", "places", &format!("places/{STAGED_PLACE}"), "sources"] {
            let path = format!("/{}/{page}", locale.tag());
            problems.extend(audited(&site, locale, &path, StatusCode::OK).await);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Names, addresses, areas and the descriptions of sources come from files
/// that somebody else wrote. Whatever they contain is shown as the text that
/// it is, and never becomes part of the page.
#[tokio::test]
async fn text_from_data_that_looks_like_markup_is_shown_as_text() {
    const HOSTILE: &str = r#"<script>alert(1)</script><img src=x onerror=alert(1)>"&'"#;
    let mut staged = staged();
    staged.detail.place.name =
        PlaceName::new(HOSTILE, Some("キケン"), Some(HOSTILE)).expect("a name");
    staged.detail.place.address = Some(Address::new(HOSTILE).expect("an address"));
    staged.detail.place.whereabouts = Some(Whereabouts::new(HOSTILE).expect("a description"));
    staged.area.name = HOSTILE.to_owned();
    staged.detail.area = Some(staged.area.clone());
    staged.source = Source::new(SourceFacts {
        slug: "sample-city-public-toilets",
        kind: SourceKind::PublicDataset,
        title: HOSTILE,
        publisher: HOSTILE,
        license: "CC-BY-4.0",
        attribution: HOSTILE,
        url: Some("https://example.org/opendata/toilets"),
    })
    .expect("a source");
    staged.detail.sources = vec![staged.source.clone()];
    let site = site(staged, Mode::Live);
    let mut problems = Vec::new();
    for locale in Locale::ALL {
        // The pages that show text from data: the areas on the first page,
        // the list, the place, and the sources.
        for page in ["", "places", &format!("places/{STAGED_PLACE}"), "sources"] {
            let path = format!("/{}/{page}", locale.tag());
            let reply = get(&site, &path).await;
            assert_eq!(reply.status, StatusCode::OK, "{path}");
            // Nothing in the text became an element or an attribute.
            assert_eq!(reply.count("script"), 0, "{path}");
            assert_eq!(reply.count("img"), 0, "{path}");
            assert_eq!(reply.count("[onerror]"), 0, "{path}");
            assert!(reply.body.contains("&lt;script&gt;"), "{path}");
            // A reader sees the text as the source wrote it.
            assert!(reply.texts("main").concat().contains(HOSTILE), "{path}");
            problems.extend(audited(&site, locale, &path, StatusCode::OK).await);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[tokio::test]
async fn reports_that_differ_are_shown_and_not_hidden() {
    let site = site(staged(), Mode::Live);
    let page = get(&site, &format!("/ja/places/{STAGED_PLACE}")).await;

    // The value that leads, with the plain statement that reports differ.
    assert_eq!(page.texts(".condition > h3")[0], "車椅子使用者用トイレ");
    assert_eq!(page.texts(".condition > .value")[0], "あり");
    assert_eq!(page.texts(".mark-disputed"), ["報告がくいちがっています"]);
    assert!(page.body.contains("くいちがう報告があります。"));
    // Both other reports, each with what it says, its date and its method.
    assert_eq!(page.texts(".condition h4"), ["ほかの報告"]);
    let others = page.texts(".condition ul > li > p");
    assert_eq!(others.len(), 2);
    assert!(others[0].starts_with("いまの情報とくいちがう報告") && others[0].ends_with("なし"));
    assert!(others[1].starts_with("以前の報告") && others[1].ends_with("なし"));
    let dates = page.attributes(".condition ul > li time", "datetime");
    assert_eq!(dates, ["2026-12-24", "2024-01-15"]);
    // How many sources say the same, and by which methods it was established.
    assert!(page.texts(".condition dd").contains(&"2".to_owned()));
    assert!(page.body.contains("現地で確認") && page.body.contains("公的機関が公表したデータ"));
}

#[tokio::test]
async fn every_value_is_shown_with_the_date_of_its_last_confirmation() {
    let site = site(staged(), Mode::Live);
    let page = get(&site, &format!("/ja/places/{STAGED_PLACE}")).await;
    assert_eq!(
        page.attributes(".condition > dl time", "datetime"),
        ["2026-12-17", "2025-01-10", "2026-12-01"]
    );
}

#[tokio::test]
async fn old_information_says_that_it_is_old() {
    let site = site(staged(), Mode::Live);
    let page = get(&site, &format!("/ja/places/{STAGED_PLACE}")).await;
    assert_eq!(page.texts(".mark-stale"), ["古い情報かもしれません"]);
    assert!(page.body.contains("情報の日付から時間がたっています。"));
    // Information that is neither old nor disputed is said to be current.
    assert_eq!(page.texts(".mark-current"), ["新しい情報です"]);
    // In the list, only what needs attention is marked.
    let list = get(&site, "/ja/places").await;
    assert_eq!(list.count(".mark-disputed"), 1);
    assert_eq!(list.count(".mark-stale"), 1);
    assert_eq!(list.count(".mark-current"), 0);
}

#[tokio::test]
async fn what_is_not_known_is_said_not_to_be_known() {
    let site = site(staged(), Mode::Live);
    let page = get(&site, &format!("/en/places/{STAGED_PLACE}")).await;
    let headings = page.texts("main h3");
    assert_eq!(headings.last().map(String::as_str), Some("Not known yet"));
    assert!(
        page.body
            .contains("This does not mean that the facility is absent.")
    );
    let unknown = page.texts("main section > ul > li");
    assert!(unknown.contains(&"Baby care facilities (such as a changing table)".to_owned()));
    assert!(unknown.contains(&"Number of all-gender toilets".to_owned()));
    assert!(!unknown.contains(&"Facilities for ostomates".to_owned()));
}

#[tokio::test]
async fn a_place_says_where_its_information_comes_from() {
    let site = site(staged(), Mode::Live);
    let page = get(&site, &format!("/ja/places/{STAGED_PLACE}")).await;
    assert!(
        page.body
            .contains("見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成")
    );
    let links = page.attributes("main a", "href");
    assert!(links.contains(&"/ja/sources#source-sample-city-public-toilets".to_owned()));
    // The license is named by itself, with its link, whatever the credit
    // line says.
    assert!(links.contains(&"https://creativecommons.org/licenses/by/4.0/".to_owned()));
    assert!(page.texts("main dt").contains(&"ライセンス".to_owned()));

    let sources = get(&site, "/ja/sources").await;
    assert_eq!(
        sources.attributes("main section", "id"),
        ["source-sample-city-public-toilets"]
    );
    assert_eq!(sources.texts("main h2"), ["公衆トイレ一覧"]);
    // The credit that the license asks for is given here in full as well.
    assert!(
        sources
            .texts("main section dd")
            .contains(&"見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成".to_owned())
    );
    let outside = sources.attributes("main a[rel~=external]", "href");
    assert_eq!(
        outside,
        [
            "https://creativecommons.org/licenses/by/4.0/",
            "https://example.org/opendata/toilets"
        ]
    );
}

#[tokio::test]
async fn the_position_is_given_in_numbers_and_as_a_link_to_a_map() {
    let site = site(staged(), Mode::Live);
    let page = get(&site, &format!("/ja/places/{STAGED_PLACE}")).await;
    assert!(page.body.contains("緯度 34.05000") && page.body.contains("経度 141.05000"));
    let map = "https://maps.gsi.go.jp/#17/34.050000/141.050000/";
    assert_eq!(
        page.attributes(&format!("a[href='{map}']"), "rel"),
        ["external noreferrer"]
    );
    assert_eq!(
        page.texts(&format!("a[href='{map}']")),
        ["地理院地図でひらく（外部サイト）"]
    );
}

#[tokio::test]
async fn each_language_shows_the_name_of_a_place_as_it_can_best_be_read() {
    let site = site(staged(), Mode::Live);
    let path = |tag: &str| format!("/{tag}/places/{STAGED_PLACE}");

    let japanese = get(&site, &path("ja")).await;
    assert_eq!(japanese.texts("h1"), ["中央公園 東トイレ"]);
    assert_eq!(japanese.texts("title"), ["中央公園 東トイレ | satorom"]);
    assert!(japanese.body.contains("チュウオウコウエン ヒガシトイレ"));

    // Easy Japanese: the reading of the dataset, above the name, in hiragana.
    let easy = get(&site, &path("ja-simple")).await;
    assert_eq!(easy.texts("h1 rt"), ["ちゅうおうこうえん ひがしといれ"]);
    assert_eq!(easy.attributes("html", "class"), ["easy"]);

    // English: the English name, and the Japanese one marked as Japanese.
    let english = get(&site, &path("en")).await;
    assert_eq!(english.texts("h1"), ["Central Park East Toilet"]);
    assert_eq!(
        english.texts("title"),
        ["Central Park East Toilet | satorom"]
    );
    assert_eq!(english.texts("dd > span[lang=ja]")[0], "中央公園 東トイレ");
    assert_eq!(english.attributes("html", "class"), Vec::<String>::new());
}

// ---------------------------------------------------------------------
// Languages
// ---------------------------------------------------------------------

#[tokio::test]
async fn the_address_without_a_language_leads_to_the_language_of_the_visitor() {
    let site = site(demo(), Mode::Demo);
    for (preference, target) in [
        (None, "/ja/"),
        (Some("en-GB,en;q=0.9"), "/en/"),
        (Some("ja-simple, ja;q=0.5"), "/ja-simple/"),
        (Some("fr, de"), "/ja/"),
    ] {
        let reply = send(&site, Method::GET, "/", preference).await;
        assert_eq!(reply.status, StatusCode::FOUND, "{preference:?}");
        assert_eq!(reply.header(LOCATION), Some(target), "{preference:?}");
        assert_eq!(reply.header(VARY), Some("Accept-Language"));
    }
}

#[tokio::test]
async fn a_language_without_a_slash_is_the_first_page_of_that_language() {
    let site = site(demo(), Mode::Demo);
    for locale in Locale::ALL {
        let reply = get(&site, &format!("/{}", locale.tag())).await;
        assert_eq!(reply.status, StatusCode::PERMANENT_REDIRECT);
        assert_eq!(
            reply.header(LOCATION),
            Some(format!("/{}/", locale.tag()).as_str())
        );
    }
}

#[tokio::test]
async fn a_language_that_is_not_offered_has_no_pages() {
    let site = site(demo(), Mode::Demo);
    for path in [
        "/fr",
        "/fr/",
        "/fr/places",
        "/JA/",
        "/ja-JP/about",
        "/%6Aa/",
        "/ja_simple/",
    ] {
        let reply = send(&site, Method::GET, path, Some("en")).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
        // The answer comes in the language that the visitor prefers.
        assert_eq!(reply.texts("h1"), ["Page not found"], "{path}");
    }
}

#[tokio::test]
async fn a_missing_page_is_reported_in_the_language_of_its_address() {
    let site = site(demo(), Mode::Demo);
    let reply = send(&site, Method::GET, "/ja/no-such-page", Some("en")).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.texts("h1"), ["ページが見つかりません"]);
    assert_eq!(reply.attributes("main a", "href"), ["/ja/"]);
    // Pages below the pages that exist are missing too.
    for path in [
        "/en/about/",
        "/en/places/",
        "/en/about/more",
        "/assets/",
        "/healthz/",
    ] {
        assert_eq!(
            get(&site, path).await.status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}

#[tokio::test]
async fn every_page_offers_itself_in_the_other_languages() {
    let site = site(demo(), Mode::Demo);
    let page = get(
        &site,
        "/ja/places?area=999997&having=toilet.ostomate_facility&page=1",
    )
    .await;
    let languages = "nav[aria-label='言語'] a";
    assert_eq!(
        page.texts(languages),
        ["日本語", "やさしい にほんご", "English"]
    );
    assert_eq!(
        page.attributes(languages, "href"),
        [
            "/ja/places?area=999997&having=toilet.ostomate_facility",
            "/ja-simple/places?area=999997&having=toilet.ostomate_facility",
            "/en/places?area=999997&having=toilet.ostomate_facility",
        ]
    );
    assert_eq!(
        page.attributes(languages, "hreflang"),
        ["ja", "ja-simple", "en"]
    );
    assert_eq!(page.attributes(languages, "lang"), ["ja", "ja", "en"]);
    assert_eq!(
        page.attributes(&format!("{languages}[aria-current=page]"), "hreflang"),
        ["ja"]
    );

    // A page that reports a failure offers the first page of each language.
    let missing = get(&site, "/en/no-such-page").await;
    let languages = "nav[aria-label='Language'] a";
    assert_eq!(
        missing.attributes(languages, "href"),
        ["/ja/", "/ja-simple/", "/en/"]
    );
    assert_eq!(missing.count(&format!("{languages}[aria-current]")), 0);
}

#[tokio::test]
async fn the_navigation_says_which_page_is_the_current_one() {
    let site = site(demo(), Mode::Demo);
    let current = "nav[aria-label='Site'] a[aria-current=page]";
    for (path, name) in [
        ("/en/", Some("Home")),
        ("/en/places?page=2", Some("Places")),
        ("/en/about", Some("About")),
        ("/en/sources", Some("Data sources")),
        ("/en/accessibility", Some("Accessibility")),
        ("/en/no-such-page", None),
    ] {
        let page = get(&site, path).await;
        let found = page.texts(current);
        assert_eq!(found.first().map(String::as_str), name, "{path}");
        assert!(found.len() <= 1, "{path}");
    }
}

/// On a page in Easy Japanese that shows no data, no kanji stands without
/// its reading: not in the text, not in the title, not in a label that only
/// a screen reader speaks.
#[tokio::test]
async fn easy_japanese_shows_no_kanji_without_a_reading() {
    let site = site(MemoryCatalog::default(), Mode::Demo);
    for page in [
        "",
        "places",
        "sources",
        "about",
        "accessibility",
        "no-such-page",
        "places?page=0",
    ] {
        let path = format!("/ja-simple/{page}");
        let reply = get(&site, &path).await;
        let document = Html::parse_document(&reply.body);
        for node in document.tree.nodes() {
            let scraper::Node::Text(text) = node.value() else {
                continue;
            };
            if !text.chars().any(is_kanji) {
                continue;
            }
            let parent = node.parent().and_then(scraper::ElementRef::wrap);
            let annotated = parent.is_some_and(|parent| parent.value().name() == "ruby");
            assert!(annotated, "{path}: {:?}", &**text);
        }
        for label in reply.attributes("[aria-label]", "aria-label") {
            assert!(!label.chars().any(is_kanji), "{path}: {label}");
        }
        assert!(reply.count("ruby") > 10, "{path}");
    }
}

// ---------------------------------------------------------------------
// The list of places
// ---------------------------------------------------------------------

#[tokio::test]
async fn the_list_is_shown_twenty_places_at_a_time() {
    let site = site(demo(), Mode::Demo);
    let first = get(&site, "/en/places").await;
    assert_eq!(first.count("main ul[role=list] > li"), 20);
    assert_eq!(first.texts("main section > p")[0], "1 to 20 of 29 places");
    assert_eq!(first.texts("title"), ["Places - Page 1 of 2 | satorom"]);
    assert_eq!(first.texts("nav.pages a"), ["Next page"]);
    assert_eq!(
        first.attributes("nav.pages a", "href"),
        ["/en/places?page=2"]
    );
    assert_eq!(first.attributes("nav.pages a", "rel"), ["next"]);

    let second = get(&site, "/en/places?page=2").await;
    assert_eq!(second.count("main ul[role=list] > li"), 9);
    assert_eq!(second.texts("main section > p")[0], "21 to 29 of 29 places");
    assert_eq!(second.texts("nav.pages a"), ["Previous page"]);
    assert_eq!(second.attributes("nav.pages a", "href"), ["/en/places"]);

    // No place is shown twice, and none is left out.
    let mut seen = BTreeSet::new();
    for page in [&first, &second] {
        seen.extend(page.attributes("main h3 > a", "href"));
    }
    assert_eq!(seen.len(), 29);
}

#[tokio::test]
async fn a_page_beyond_the_last_says_so_and_leads_back() {
    let site = site(demo(), Mode::Demo);
    let page = get(&site, "/en/places?area=999989&page=7").await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(
        page.texts("main section > p")[0],
        "There are no places on this page."
    );
    assert_eq!(
        page.attributes("main section a", "href"),
        ["/en/places?area=999989"]
    );
}

#[tokio::test]
async fn the_list_can_be_narrowed_to_an_area_and_to_facilities() {
    let site = site(demo(), Mode::Demo);
    let town = get(&site, "/ja/places?area=999989").await;
    assert_eq!(town.count("main ul[role=list] > li"), 5);
    // The form shows the conditions that are in force.
    assert_eq!(
        town.attributes("select#area option[selected]", "value"),
        ["999989"]
    );
    assert_eq!(town.count("input[name=having][checked]"), 0);
    assert_eq!(town.texts("form a"), ["条件をなくす"]);

    let narrowed = get(&site, "/ja/places?having=toilet.ostomate_facility").await;
    let shown = narrowed.count("main ul[role=list] > li");
    assert!(shown > 0 && shown < 20, "{shown}");
    assert_eq!(
        narrowed.attributes("input[name=having][checked]", "value"),
        ["toilet.ostomate_facility"]
    );
    // Every place that is shown is reported to have the facility.
    for place in narrowed.attributes("main h3 > a", "href") {
        let page = get(&site, &place).await;
        let names = page.texts(".condition > h3");
        let values = page.texts(".condition > .value");
        let at = names.iter().position(|name| name == "オストメイト用設備");
        assert_eq!(at.map(|at| values[at].as_str()), Some("あり"), "{place}");
    }

    // Without a condition there is nothing to clear.
    assert_eq!(get(&site, "/ja/places").await.count("form a"), 0);
}

#[tokio::test]
async fn an_area_without_places_is_shown_as_the_condition_that_it_is() {
    let site = site(demo(), Mode::Demo);
    let page = get(&site, "/en/places?area=13118").await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(
        page.attributes("select#area option[selected]", "value"),
        ["131181"]
    );
    assert_eq!(
        page.texts("main section > p")[0],
        "No place matches these conditions."
    );
}

#[tokio::test]
async fn a_filter_that_the_vocabulary_lacks_is_passed_over() {
    let site = site(demo(), Mode::Demo);
    let page = get(
        &site,
        "/en/places?having=toilet.no_such_thing&having=%3Cb%3E",
    )
    .await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.count("main ul[role=list] > li"), 20);
    assert_eq!(page.count("input[name=having][checked]"), 0);
}

#[tokio::test]
async fn an_address_that_cannot_be_read_is_refused() {
    let site = site(demo(), Mode::Demo);
    for query in [
        "area=tokyo",
        "area=131180",
        "page=0",
        "page=two",
        "page=",
        "page=1&page=1",
        "area=&area=",
    ] {
        let reply = get(&site, &format!("/en/places?{query}")).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(reply.texts("h1"), ["This address is not valid"], "{query}");
    }
}

#[tokio::test]
async fn the_form_asks_the_list_itself_and_changes_nothing() {
    let site = site(demo(), Mode::Demo);
    let page = get(&site, "/ja-simple/places?page=2").await;
    assert_eq!(page.attributes("form", "method"), ["get"]);
    assert_eq!(page.attributes("form", "action"), ["/ja-simple/places"]);
    assert_eq!(page.attributes("form select", "name"), ["area"]);
    assert_eq!(page.count("form input[type=checkbox][name=having]"), 3);
    assert_eq!(page.count("form input[type=hidden]"), 0);
}

// ---------------------------------------------------------------------
// One place
// ---------------------------------------------------------------------

#[tokio::test]
async fn only_a_published_place_has_a_page() {
    let catalog = demo();
    let known = every_place(&catalog).await[0];
    let site = site(catalog, Mode::Demo);
    assert_eq!(
        get(&site, &format!("/ja/places/{known}")).await.status,
        StatusCode::OK
    );
    for id in [
        "00000000-0000-4000-8000-000000000000".to_owned(),
        "1".to_owned(),
        known.to_string().to_uppercase(),
        known.to_string().replace('-', ""),
        format!("{known}/"),
        format!("{known}.json"),
    ] {
        let reply = get(&site, &format!("/ja/places/{id}")).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{id}");
    }
}

#[tokio::test]
async fn the_demonstration_shows_fresh_data_and_old_data() {
    let catalog = demo();
    let site = site(catalog, Mode::Demo);
    let city = get(&site, "/ja/places?area=999997").await;
    assert_eq!(city.count(".mark-stale"), 0);
    let town = get(&site, "/ja/places?area=999989").await;
    assert!(town.count(".mark-stale") > 0);
    assert_eq!(town.count(".mark-disputed"), 0);
}

// ---------------------------------------------------------------------
// What the site says about itself
// ---------------------------------------------------------------------

#[tokio::test]
async fn a_demonstration_says_on_every_page_that_it_is_one() {
    let catalog = demo();
    let place = every_place(&catalog).await[0];
    let demo = site(catalog, Mode::Demo);
    let live = site(staged(), Mode::Live);
    for locale in Locale::ALL {
        for page in [
            "",
            "places",
            &format!("places/{place}"),
            "about",
            "sources",
            "accessibility",
            "none",
        ] {
            let path = format!("/{}/{page}", locale.tag());
            let shown = get(&demo, &path).await;
            let said = shown.texts("header .demo strong");
            assert_eq!(said.len(), 1, "{path}");
            assert_ne!(said[0], "", "{path}");
            assert_eq!(
                shown.attributes("meta[name=robots]", "content"),
                ["noindex"],
                "{path}"
            );
            assert_eq!(get(&live, &path).await.count("header .demo"), 0, "{path}");
        }
    }
    assert_eq!(
        get(&demo, "/ja/").await.texts("header .demo strong"),
        ["これはデモです"]
    );
    assert_eq!(
        get(&demo, "/en/").await.texts("header .demo strong"),
        ["This is a demonstration"]
    );
    // The real site may be found by search engines; its failures may not.
    assert_eq!(get(&live, "/ja/").await.count("meta[name=robots]"), 0);
    assert_eq!(get(&live, "/ja/none").await.count("meta[name=robots]"), 1);

    assert_eq!(
        get(&demo, "/robots.txt").await.body,
        "User-agent: *\nDisallow: /\n"
    );
    assert_eq!(
        get(&live, "/robots.txt").await.body,
        "User-agent: *\nDisallow:\n"
    );
}

#[tokio::test]
async fn the_first_page_lists_the_areas_with_their_places() {
    let site = site(demo(), Mode::Demo);
    let page = get(&site, "/en/").await;
    assert_eq!(page.texts("main ul[role=list] a"), ["架空町", "見本市"]);
    assert_eq!(
        page.texts("main ul[role=list] span:not([lang])"),
        ["5 places", "24 places"]
    );
    assert_eq!(
        page.attributes("main ul[role=list] a", "href"),
        ["/en/places?area=999989", "/en/places?area=999997"]
    );
}

#[tokio::test]
async fn links_that_leave_the_site_say_so_and_tell_nothing() {
    let site = site(staged(), Mode::Live);
    for (locale, note) in [
        (Locale::Ja, "（外部サイト）"),
        (Locale::En, "(external site)"),
    ] {
        for page in [
            "about",
            "accessibility",
            "sources",
            &format!("places/{STAGED_PLACE}"),
        ] {
            let reply = get(&site, &format!("/{}/{page}", locale.tag())).await;
            let outside = reply.texts("a[href^=http]");
            assert!(!outside.is_empty(), "{page}");
            assert!(
                outside.iter().all(|text| text.ends_with(note)),
                "{page}: {outside:?}"
            );
            let rels = reply.attributes("a[href^=http]", "rel");
            assert!(
                rels.iter().all(|rel| rel == "external noreferrer"),
                "{page}: {rels:?}"
            );
            assert_eq!(reply.count("a[target]"), 0);
        }
    }
}

// ---------------------------------------------------------------------
// Files, and signs of life
// ---------------------------------------------------------------------

#[tokio::test]
async fn the_stylesheet_is_served_under_the_address_that_the_pages_name() {
    let site = site(demo(), Mode::Demo);
    let page = get(&site, "/ja/").await;
    let address = page.attributes("link[rel=stylesheet]", "href");
    assert_eq!(address.len(), 1);

    let stylesheet = get(&site, &address[0]).await;
    assert_eq!(stylesheet.status, StatusCode::OK);
    assert_eq!(
        stylesheet.header(CONTENT_TYPE),
        Some("text/css; charset=utf-8")
    );
    assert_eq!(
        stylesheet.header(CACHE_CONTROL),
        Some("public, max-age=31536000, immutable")
    );
    assert_eq!(stylesheet.body, crate::assets::STYLESHEET);

    // Any other name, an old fingerprint among them, is not served.
    for path in [
        "/assets/site.css",
        "/assets/site-0000000000000000.css",
        "/assets/../Cargo.toml",
    ] {
        assert_eq!(
            get(&site, path).await.status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}

#[tokio::test]
async fn pages_are_asked_for_again_every_time() {
    let site = site(demo(), Mode::Demo);
    for path in ["/ja/", "/ja/places", "/ja/none"] {
        assert_eq!(
            get(&site, path).await.header(CACHE_CONTROL),
            Some("no-cache"),
            "{path}"
        );
    }
}

#[tokio::test]
async fn the_program_says_that_it_runs_and_that_it_can_serve() {
    let site = site(demo(), Mode::Demo);
    let alive = get(&site, "/healthz").await;
    assert_eq!(
        (alive.status, alive.body.as_str()),
        (StatusCode::OK, "ok\n")
    );
    let ready = get(&site, "/readyz").await;
    assert_eq!(
        (ready.status, ready.body.as_str()),
        (StatusCode::OK, "ready\n")
    );
}

#[tokio::test]
async fn a_page_can_be_asked_for_without_its_body() {
    let site = site(demo(), Mode::Demo);
    let reply = send(&site, Method::HEAD, "/ja/places", None).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.header(CONTENT_TYPE), Some("text/html; charset=utf-8"));
    assert_eq!(reply.body, "");
}

#[tokio::test]
async fn nothing_on_the_site_can_be_changed() {
    let site = site(demo(), Mode::Demo);
    for method in [Method::POST, Method::PUT, Method::DELETE, Method::PATCH] {
        for path in ["/ja/", "/ja/places", "/healthz"] {
            let reply = send(&site, method.clone(), path, None).await;
            assert_eq!(
                reply.status,
                StatusCode::METHOD_NOT_ALLOWED,
                "{method} {path}"
            );
        }
    }
}

// ---------------------------------------------------------------------
// When the catalog cannot be read
// ---------------------------------------------------------------------

/// A catalog that never answers.
#[derive(Debug, Clone, Copy)]
struct Broken;

fn away<T>() -> Result<T, CatalogError> {
    Err(CatalogError::new(
        "the store is away: host=db.internal password=hunter2",
    ))
}

impl Catalog for Broken {
    fn areas(&self) -> impl Future<Output = Result<Vec<AreaCount>, CatalogError>> + Send {
        ready(away())
    }

    fn places(
        &self,
        _query: &PlaceQuery,
    ) -> impl Future<Output = Result<PlacePage, CatalogError>> + Send {
        ready(away())
    }

    fn place(
        &self,
        _id: PlaceId,
    ) -> impl Future<Output = Result<Option<PlaceDetail>, CatalogError>> + Send {
        ready(away())
    }

    fn sources(&self) -> impl Future<Output = Result<Vec<SourceListing>, CatalogError>> + Send {
        ready(away())
    }
}

/// A catalog that is away until it is told to answer again.
#[derive(Debug, Clone)]
struct Flaky {
    inner: Staged,
    away: Arc<AtomicBool>,
}

impl Flaky {
    fn is_away(&self) -> bool {
        self.away.load(Ordering::SeqCst)
    }
}

impl Catalog for Flaky {
    async fn areas(&self) -> Result<Vec<AreaCount>, CatalogError> {
        if self.is_away() {
            return away();
        }
        self.inner.areas().await
    }

    async fn places(&self, query: &PlaceQuery) -> Result<PlacePage, CatalogError> {
        if self.is_away() {
            return away();
        }
        self.inner.places(query).await
    }

    async fn place(&self, id: PlaceId) -> Result<Option<PlaceDetail>, CatalogError> {
        if self.is_away() {
            return away();
        }
        self.inner.place(id).await
    }

    async fn sources(&self) -> Result<Vec<SourceListing>, CatalogError> {
        if self.is_away() {
            return away();
        }
        self.inner.sources().await
    }
}

/// Nothing remembers a failure: the next request asks the catalog again.
#[tokio::test]
async fn the_site_serves_again_as_soon_as_the_catalog_answers_again() {
    let away = Arc::new(AtomicBool::new(true));
    let flaky = Flaky {
        inner: staged(),
        away: Arc::clone(&away),
    };
    let site = site(flaky, Mode::Live);
    let unavailable = StatusCode::SERVICE_UNAVAILABLE;
    assert_eq!(get(&site, "/ja/places").await.status, unavailable);
    assert_eq!(get(&site, "/readyz").await.status, unavailable);

    away.store(false, Ordering::SeqCst);
    assert_eq!(get(&site, "/ja/places").await.status, StatusCode::OK);
    let ready = get(&site, "/readyz").await;
    assert_eq!(
        (ready.status, ready.body.as_str()),
        (StatusCode::OK, "ready\n")
    );
}

#[tokio::test]
async fn a_failure_is_reported_to_the_visitor_without_its_cause() {
    let site = site(Broken, Mode::Live);
    let mut problems = Vec::new();
    for locale in Locale::ALL {
        let tag = locale.tag();
        for page in ["", "places", &format!("places/{STAGED_PLACE}"), "sources"] {
            let path = format!("/{tag}/{page}");
            problems.extend(audited(&site, locale, &path, StatusCode::SERVICE_UNAVAILABLE).await);
            let reply = get(&site, &path).await;
            assert!(!reply.body.contains("hunter2") && !reply.body.contains("db.internal"));
            assert_eq!(reply.count("meta[name=robots]"), 1);
        }
        // The pages that need no data are still there.
        for page in ["about", "accessibility"] {
            assert_eq!(
                get(&site, &format!("/{tag}/{page}")).await.status,
                StatusCode::OK
            );
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(
        get(&site, "/en/places").await.texts("h1"),
        ["This page cannot be shown now"]
    );

    // The program runs, but it cannot serve.
    assert_eq!(get(&site, "/healthz").await.status, StatusCode::OK);
    let ready = get(&site, "/readyz").await;
    assert_eq!(
        (ready.status, ready.body.as_str()),
        (StatusCode::SERVICE_UNAVAILABLE, "not ready\n")
    );
}

/// What a store says that cannot be reached: a failure with another under it,
/// whose words come from outside and could move text on a screen.
#[derive(Debug, thiserror::Error)]
#[error("the store says where it looked")]
struct NotReached(#[source] io::Error);

/// A catalog that cannot be read, for a cause that has a cause under it.
#[derive(Debug, Clone, Copy)]
struct Lost;

fn lost<T>() -> Result<T, CatalogError> {
    let below = io::Error::other("gone\u{1b}[2J\r\n\u{202e}away");
    Err(CatalogError::new(NotReached(below)))
}

impl Catalog for Lost {
    fn areas(&self) -> impl Future<Output = Result<Vec<AreaCount>, CatalogError>> + Send {
        ready(lost())
    }

    fn places(
        &self,
        _query: &PlaceQuery,
    ) -> impl Future<Output = Result<PlacePage, CatalogError>> + Send {
        ready(lost())
    }

    fn place(
        &self,
        _id: PlaceId,
    ) -> impl Future<Output = Result<Option<PlaceDetail>, CatalogError>> + Send {
        ready(lost())
    }

    fn sources(&self) -> impl Future<Output = Result<Vec<SourceListing>, CatalogError>> + Send {
        ready(lost())
    }
}

/// The line says the cause in words, with each cause under it, and what came
/// from outside in it cannot act on a terminal. A page and `/readyz` write the
/// same line.
#[tokio::test]
async fn the_log_says_the_cause_of_a_catalog_that_cannot_be_read_in_words() {
    let site = site(Lost, Mode::Live);
    for path in ["/en/places", "/readyz"] {
        listen();
        assert_eq!(
            get(&site, path).await.status,
            StatusCode::SERVICE_UNAVAILABLE
        );

        let log = logged();
        let said: Vec<&str> = log
            .lines()
            .filter(|line| line.contains("cannot be read"))
            // The time of a line stands before the first space.
            .filter_map(|line| line.split_once(' ').map(|(_, said)| said.trim_start()))
            .collect();
        assert_eq!(
            said,
            [concat!(
                "ERROR satorom_web::app: the catalog cannot be read ",
                r#"cause="the store says where it looked: gone\u{1b}[2J\r\n\u{202e}away""#
            )],
            "{path}: {log}"
        );
    }
}
