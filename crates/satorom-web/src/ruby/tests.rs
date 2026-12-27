use super::{Piece, hiragana, is_kanji, pieces, to_html, to_plain};

fn html(text: &str) -> String {
    to_html(text).into_string()
}

#[test]
fn text_without_readings_is_one_plain_piece() {
    assert_eq!(pieces("トイレを さがす"), [Piece::Text("トイレを さがす")]);
    assert_eq!(pieces(""), []);
    assert_eq!(html("トイレを さがす"), "トイレを さがす");
    assert_eq!(to_plain("トイレを さがす"), "トイレを さがす");
}

#[test]
fn a_reading_belongs_to_the_kanji_just_before_it() {
    assert_eq!(
        pieces("近《ちか》くの場所《ばしょ》をさがす"),
        [
            Piece::Ruby {
                base: "近",
                reading: "ちか"
            },
            Piece::Text("くの"),
            Piece::Ruby {
                base: "場所",
                reading: "ばしょ"
            },
            Piece::Text("をさがす"),
        ]
    );
    assert_eq!(
        html("場所《ばしょ》をさがす"),
        "<ruby>場所<rp>（</rp><rt>ばしょ</rt><rp>）</rp></ruby>をさがす"
    );
    assert_eq!(
        to_plain("近《ちか》くの場所《ばしょ》をさがす"),
        "ちかくのばしょをさがす"
    );
}

#[test]
fn the_repetition_mark_counts_as_a_kanji() {
    assert_eq!(
        pieces("人々《ひとびと》"),
        [Piece::Ruby {
            base: "人々",
            reading: "ひとびと"
        }]
    );
    assert!(is_kanji('々'));
    assert!(is_kanji('車'));
    assert!(is_kanji('𠮷'));
    for other in ['あ', 'ア', 'a', '1', '１', '、', '《', ' '] {
        assert!(!is_kanji(other), "{other:?}");
    }
}

#[test]
fn a_start_mark_sets_the_base_when_it_is_not_kanji_alone() {
    assert_eq!(
        pieces("これは｜お知らせ《おしらせ》です"),
        [
            Piece::Text("これは"),
            Piece::Ruby {
                base: "お知らせ",
                reading: "おしらせ"
            },
            Piece::Text("です"),
        ]
    );
    // The mark also ends a run of kanji that would otherwise be one base.
    assert_eq!(
        pieces("東京｜都《と》"),
        [
            Piece::Text("東京"),
            Piece::Ruby {
                base: "都",
                reading: "と"
            }
        ]
    );
    assert_eq!(
        to_plain("これは｜お知らせ《おしらせ》です"),
        "これはおしらせです"
    );
}

#[test]
fn numbers_and_readings_can_follow_each_other_closely() {
    assert_eq!(
        html("2026年《ねん》11月《がつ》27日《にち》"),
        "2026<ruby>年<rp>（</rp><rt>ねん</rt><rp>）</rp></ruby>\
         11<ruby>月<rp>（</rp><rt>がつ</rt><rp>）</rp></ruby>\
         27<ruby>日<rp>（</rp><rt>にち</rt><rp>）</rp></ruby>"
    );
}

#[test]
fn marks_that_form_no_annotation_are_kept_as_written() {
    // Brackets with nothing to annotate are brackets.
    assert_eq!(
        pieces("《はじめに》を読む"),
        [Piece::Text("《はじめに》"), Piece::Text("を読む")]
    );
    assert_eq!(to_plain("ひらがな《かな》"), "ひらがな《かな》");
    // A reading that never ends, an empty reading, and a start mark alone.
    assert_eq!(to_plain("場所《ばしょ"), "場所《ばしょ");
    assert_eq!(to_plain("場所《》です"), "場所《》です");
    assert_eq!(to_plain("A｜B"), "A｜B");
    assert_eq!(to_plain("》《"), "》《");
}

#[test]
fn everything_is_escaped() {
    assert_eq!(html("<b>&\"'"), "&lt;b&gt;&amp;&quot;'");
    assert_eq!(
        html("｜<i>《<s>》"),
        "<ruby>&lt;i&gt;<rp>（</rp><rt>&lt;s&gt;</rt><rp>）</rp></ruby>"
    );
}

#[test]
fn without_markup_the_reading_takes_the_place_of_the_kanji() {
    assert_eq!(to_plain("ぜんぶの 地域《ちいき》"), "ぜんぶの ちいき");
    assert_eq!(
        to_plain("2026年《ねん》11月《がつ》｜1日《ついたち》"),
        "2026ねん11がつついたち"
    );
    assert!(
        !to_plain("使《つか》いやすさ（アクセシビリティ）")
            .chars()
            .any(is_kanji)
    );
}

#[test]
fn readings_of_names_are_turned_into_hiragana() {
    assert_eq!(
        hiragana("チュウオウコウエン トイレ"),
        "ちゅうおうこうえん といれ"
    );
    assert_eq!(hiragana("ヴァイオリン・ヵヶ"), "ゔぁいおりん・ゕゖ");
    // What is not katakana is kept: the long-vowel mark, hiragana, kanji, Latin.
    assert_eq!(hiragana("センター ABC 駅まえ"), "せんたー ABC 駅まえ");
    assert_eq!(hiragana(""), "");
}
