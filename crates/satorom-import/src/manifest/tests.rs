use satorom_domain::area::AreaCodeError;
use satorom_domain::provenance::SourceError;
use time::macros::date;

use super::{Layout, Manifest, ManifestError};

const MANIFEST: &str = r#"
format = 1

[source]
slug = "mihon-city-public-toilets"
title = "公衆トイレ一覧"
publisher = "見本市"
license = "CC-BY-4.0"
attribution = "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成"
url = "https://example.org/opendata/public-toilets"

[dataset]
layout = "public-toilets"
as_of = "2026-10-01"
"#;

#[test]
fn a_manifest_states_the_source_the_layout_and_the_date() {
    let manifest = Manifest::parse(MANIFEST).unwrap();
    assert_eq!(manifest.source.slug().as_str(), "mihon-city-public-toilets");
    assert_eq!(manifest.source.title(), "公衆トイレ一覧");
    assert_eq!(manifest.source.publisher(), "見本市");
    assert_eq!(manifest.source.license().code, "CC-BY-4.0");
    assert_eq!(
        manifest.source.attribution(),
        "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成"
    );
    assert_eq!(
        manifest.source.url().unwrap().as_str(),
        "https://example.org/opendata/public-toilets"
    );
    assert_eq!(manifest.layout, Layout::PublicToilets);
    assert_eq!(manifest.layout.as_str(), "public-toilets");
    assert_eq!(manifest.as_of, date!(2026 - 10 - 01));
    assert_eq!(manifest.default_area, None);
}

#[test]
fn a_manifest_may_name_the_area_of_a_file_that_covers_one_municipality() {
    let text = format!("{MANIFEST}area_code = \"999997\"\narea_name = \" 見本市 \"\n");
    let area = Manifest::parse(&text).unwrap().default_area.unwrap();
    assert_eq!(area.code.as_str(), "99999");
    assert_eq!(area.name, "見本市");
}

#[test]
fn half_an_area_is_refused() {
    let only_code = format!("{MANIFEST}area_code = \"999997\"\n");
    assert_eq!(Manifest::parse(&only_code), Err(ManifestError::HalfAnArea));
    let only_name = format!("{MANIFEST}area_name = \"見本市\"\n");
    assert_eq!(Manifest::parse(&only_name), Err(ManifestError::HalfAnArea));
}

#[test]
fn a_wrong_area_is_refused() {
    let wrong_code = format!("{MANIFEST}area_code = \"999990\"\narea_name = \"見本市\"\n");
    assert_eq!(
        Manifest::parse(&wrong_code),
        Err(ManifestError::AreaCode(AreaCodeError::CheckDigit))
    );
    let blank_name = format!("{MANIFEST}area_code = \"999997\"\narea_name = \"　\"\n");
    assert!(matches!(
        Manifest::parse(&blank_name),
        Err(ManifestError::AreaName(_))
    ));
}

#[test]
fn text_that_is_not_the_expected_toml_is_refused() {
    assert!(matches!(
        Manifest::parse("format = "),
        Err(ManifestError::Syntax(_))
    ));
    assert!(matches!(
        Manifest::parse("format = 1"),
        Err(ManifestError::Syntax(_))
    ));
    // A field that the format does not know is an error, not something to skip.
    let unknown = MANIFEST.replace("publisher =", "licensor = \"x\"\npublisher =");
    assert!(matches!(
        Manifest::parse(&unknown),
        Err(ManifestError::Syntax(_))
    ));
}

#[test]
fn another_format_is_refused() {
    // An older one as well as a newer one.
    for found in [0, 2] {
        let text = MANIFEST.replace("format = 1", &format!("format = {found}"));
        assert_eq!(
            Manifest::parse(&text),
            Err(ManifestError::UnsupportedFormat { found })
        );
    }
}

#[test]
fn a_file_of_another_format_is_refused_for_its_format_whatever_else_it_holds() {
    let text = MANIFEST
        .replace("format = 1", "format = 2")
        .replace("[dataset]", "[dataset]\ncalendar = \"gregorian\"");
    assert_eq!(
        Manifest::parse(&text),
        Err(ManifestError::UnsupportedFormat { found: 2 })
    );
}

/// What the refusal of a manifest says to the operator.
fn refusal(text: &str) -> String {
    Manifest::parse(text).unwrap_err().to_string()
}

#[test]
fn a_date_without_quotation_marks_is_refused_with_how_it_is_written() {
    for written in ["2026-10-01", "20261001"] {
        let text = MANIFEST.replace("\"2026-10-01\"", written);
        assert_eq!(
            refusal(&text),
            "`as_of` is written in quotation marks, as in `as_of = \"2026-10-01\"`",
            "{written}"
        );
    }
}

#[test]
fn a_credit_that_nobody_can_see_is_no_credit() {
    let text = MANIFEST.replace(
        "attribution = \"見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成\"",
        "attribution = \"\u{200B}\"",
    );
    assert_eq!(
        refusal(&text),
        "the attribution of the source: the text holds no letter and no digit"
    );
}

#[test]
fn the_area_of_a_manifest_is_a_municipality() {
    let text = format!("{MANIFEST}area_code = \"130001\"\narea_name = \"東京都\"\n");
    assert_eq!(
        refusal(&text),
        "the default area is a whole prefecture, which is no area: \
         leave `area_code` and `area_name` out, and the rows say where each place lies"
    );
}

#[test]
fn a_source_under_unknown_terms_is_refused() {
    let text = MANIFEST.replace("CC-BY-4.0\"", "Proprietary\"");
    assert_eq!(
        Manifest::parse(&text),
        Err(ManifestError::Source(SourceError::UnknownLicense(
            "Proprietary".to_owned()
        )))
    );
}

#[test]
fn an_unknown_layout_is_refused() {
    let text = MANIFEST.replace("public-toilets\"\nas_of", "parks\"\nas_of");
    assert_eq!(
        Manifest::parse(&text),
        Err(ManifestError::UnknownLayout("parks".to_owned()))
    );
}

#[test]
fn only_a_real_calendar_date_is_a_date() {
    for refused in [
        "2026-13-01",
        "2026-02-30",
        "2026/10/01",
        "令和8年10月1日",
        "",
        "2026-10-01T00:00",
    ] {
        let text = MANIFEST.replace("2026-10-01", refused);
        assert_eq!(
            Manifest::parse(&text),
            Err(ManifestError::Date(refused.to_owned()))
        );
    }
}
