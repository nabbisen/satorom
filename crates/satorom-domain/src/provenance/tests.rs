use super::{
    HttpUrl, LICENSES, License, Source, SourceError, SourceFacts, SourceId, SourceKind, SourceSlug,
};
use crate::text::TextError;

fn facts() -> SourceFacts<'static> {
    SourceFacts {
        slug: "mihon-city-public-toilets",
        kind: SourceKind::PublicDataset,
        title: " 公衆トイレ一覧 ",
        publisher: "見本市",
        license: "CC-BY-4.0",
        attribution: "見本市「公衆トイレ一覧」（CC BY 4.0）",
        url: Some("https://example.org/opendata/toilets"),
    }
}

#[test]
fn a_source_is_made_from_checked_and_cleaned_facts() {
    let source = Source::new(facts()).unwrap();
    assert_eq!(source.slug().as_str(), "mihon-city-public-toilets");
    assert_eq!(source.id(), SourceId::for_slug(source.slug()));
    assert_eq!(source.kind(), SourceKind::PublicDataset);
    assert_eq!(source.title(), "公衆トイレ一覧");
    assert_eq!(source.publisher(), "見本市");
    assert_eq!(source.license().code, "CC-BY-4.0");
    assert_eq!(
        source.attribution(),
        "見本市「公衆トイレ一覧」（CC BY 4.0）"
    );
    assert_eq!(
        source.url().unwrap().as_str(),
        "https://example.org/opendata/toilets"
    );
}

#[test]
fn a_source_may_have_no_page() {
    let source = Source::new(SourceFacts {
        url: None,
        ..facts()
    })
    .unwrap();
    assert_eq!(source.url(), None);
}

#[test]
fn the_identifier_of_a_source_follows_from_its_slug() {
    let slug = SourceSlug::new("a-source").unwrap();
    assert_eq!(SourceId::for_slug(&slug), SourceId::for_slug(&slug));
    assert_ne!(
        SourceId::for_slug(&slug),
        SourceId::for_slug(&SourceSlug::new("b-source").unwrap())
    );
}

#[test]
fn a_slug_is_lower_case_groups_joined_by_single_hyphens() {
    for accepted in ["a", "tokyo13-toilets-2026", "x1-y2"] {
        assert!(SourceSlug::new(accepted).is_ok(), "{accepted:?}");
    }
    for refused in ["", "-a", "a-", "a--b", "A-b", "a_b", "a b", "見本"] {
        assert_eq!(
            SourceSlug::new(refused),
            Err(SourceError::Slug(refused.to_owned()))
        );
    }
    assert!(SourceSlug::new(&"a".repeat(SourceSlug::MAX_LENGTH)).is_ok());
    assert!(SourceSlug::new(&"a".repeat(SourceSlug::MAX_LENGTH + 1)).is_err());
}

#[test]
fn a_source_under_unknown_terms_is_refused() {
    assert_eq!(
        Source::new(SourceFacts {
            license: "All-Rights-Reserved",
            ..facts()
        }),
        Err(SourceError::UnknownLicense(
            "All-Rights-Reserved".to_owned()
        ))
    );
}

/// Data that must be shared alike cannot be kept apart in what the platform
/// publishes yet. Its license is refused, and the refusal says why, so that
/// nobody takes it for a mistake in the manifest.
#[test]
fn a_source_under_a_license_that_asks_for_sharing_alike_is_refused_with_the_reason() {
    for code in License::SHARE_ALIKE {
        assert_eq!(License::by_code(code), None);
        let refused = Source::new(SourceFacts {
            license: code,
            ..facts()
        })
        .unwrap_err();
        assert_eq!(refused, SourceError::ShareAlikeLicense(code.to_owned()));
        let said = refused.to_string();
        assert!(said.contains(code) && said.contains("shared under the same terms"));
    }
}

#[test]
fn the_refusal_of_an_unknown_license_names_the_licenses_that_are_accepted() {
    let said = SourceError::UnknownLicense("All-Rights-Reserved".to_owned()).to_string();
    assert_eq!(
        said,
        "the license `All-Rights-Reserved` is not known to the platform, which accepts: \
         Apache-2.0, CC-BY-4.0, CC-BY-2.1-JP, CC0-1.0, PDL-1.0"
    );
}

#[test]
fn a_source_needs_a_title_a_publisher_and_a_credit() {
    assert_eq!(
        Source::new(SourceFacts {
            title: "　",
            ..facts()
        }),
        Err(SourceError::Text {
            field: "title",
            error: TextError::Empty
        })
    );
    assert_eq!(
        Source::new(SourceFacts {
            publisher: "",
            ..facts()
        }),
        Err(SourceError::Text {
            field: "publisher",
            error: TextError::Empty
        })
    );
    assert_eq!(
        Source::new(SourceFacts {
            attribution: "",
            ..facts()
        }),
        Err(SourceError::Text {
            field: "attribution",
            error: TextError::Empty
        })
    );
}

#[test]
fn only_plain_web_addresses_are_accepted() {
    for accepted in [
        "https://example.org",
        "http://example.org/a?b=c&d=%E3%81%82#e",
    ] {
        assert_eq!(HttpUrl::new(accepted).unwrap().as_str(), accepted);
    }
    for refused in [
        "",
        "https://",
        "example.org",
        "javascript:alert(1)",
        "data:text/html,x",
        "//example.org",
        "https://example.org/a b",
        "https://example.org/\"onmouseover=\"x",
        "https://example.org/<script>",
        "https://例え.jp/",
        " https://example.org",
    ] {
        assert_eq!(
            HttpUrl::new(refused),
            Err(SourceError::Url(refused.to_owned())),
            "{refused:?}"
        );
    }
    let long = format!("https://example.org/{}", "a".repeat(HttpUrl::MAX_LENGTH));
    assert!(HttpUrl::new(&long).is_err());
}

#[test]
fn licenses_are_found_by_their_code_and_point_to_their_text() {
    for license in &LICENSES {
        assert_eq!(License::by_code(license.code), Some(license));
        assert!(HttpUrl::new(license.url).is_ok());
        assert_ne!(license.name, "");
    }
    assert_eq!(License::by_code("cc-by-4.0"), None);
}

#[test]
fn source_kinds_round_trip_through_their_stored_names() {
    assert_eq!(
        SourceKind::from_name(SourceKind::PublicDataset.as_str()),
        Some(SourceKind::PublicDataset)
    );
    assert_eq!(SourceKind::from_name("rumour"), None);
}
