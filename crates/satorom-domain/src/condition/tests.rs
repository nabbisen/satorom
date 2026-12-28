use std::collections::BTreeSet;

use proptest::prelude::*;
use time::macros::{date, datetime};
use time::{Date, Duration, OffsetDateTime};
use uuid::Uuid;

use super::{Agreement, Claim, Condition, Difference, Freshness, Standing, derive};
use crate::observation::Method;
use crate::value::{AttributeValue, Unit, ValueType};
use crate::vocabulary::RecencyPolicy;

/// A year of freshness and a dispute window of sixty days, as for built features.
const POLICY: RecencyPolicy = RecencyPolicy {
    fresh_days: 365,
    dispute_window_days: 60,
};

const YES: AttributeValue = AttributeValue::Boolean(true);
const NO: AttributeValue = AttributeValue::Boolean(false);

fn source(number: u128) -> Uuid {
    Uuid::from_u128(number)
}

/// A claim that was recorded at noon of its own date.
fn claim(value: AttributeValue, date: Date, method: Method, source_number: u128) -> Claim {
    Claim {
        value,
        date,
        method,
        independence: source(source_number),
        recorded_at: date.midnight().assume_utc() + Duration::hours(12),
    }
}

fn read(claims: &[Claim]) -> Condition {
    derive(&ValueType::Boolean, POLICY, claims).expect("there are claims")
}

fn methods(methods: &[Method]) -> BTreeSet<Method> {
    methods.iter().copied().collect()
}

#[test]
fn nothing_is_said_where_there_is_no_claim() {
    assert_eq!(derive(&ValueType::Boolean, POLICY, &[]), None);
}

#[test]
fn a_single_declaration_stands_alone() {
    let condition = read(&[claim(
        YES,
        date!(2026 - 04 - 01),
        Method::OfficialDataset,
        1,
    )]);
    assert_eq!(
        condition,
        Condition {
            value: YES,
            agreement: Agreement::Agreed,
            last_confirmed_on: date!(2026 - 04 - 01),
            fresh_until: date!(2027 - 04 - 01),
            supporting_sources: 1,
            methods: methods(&[Method::OfficialDataset]),
            differences: vec![],
        }
    );
}

#[test]
fn independent_sources_that_agree_are_counted_and_the_latest_date_is_kept() {
    let condition = read(&[
        claim(YES, date!(2026 - 04 - 01), Method::OfficialDataset, 1),
        claim(YES, date!(2026 - 06 - 15), Method::OwnerStatement, 2),
    ]);
    assert_eq!(condition.agreement, Agreement::Agreed);
    assert_eq!(condition.supporting_sources, 2);
    assert_eq!(condition.last_confirmed_on, date!(2026 - 06 - 15));
    assert_eq!(condition.fresh_until, date!(2027 - 06 - 15));
    assert_eq!(
        condition.methods,
        methods(&[Method::OfficialDataset, Method::OwnerStatement])
    );
}

#[test]
fn a_source_has_one_voice_and_it_is_its_latest() {
    // The same dataset, imported three times: it does not confirm itself,
    // and its own older statement is not held against it.
    let condition = read(&[
        claim(NO, date!(2025 - 04 - 01), Method::OfficialDataset, 1),
        claim(YES, date!(2026 - 04 - 01), Method::OfficialDataset, 1),
        claim(YES, date!(2026 - 03 - 01), Method::OfficialDataset, 1),
    ]);
    assert_eq!(condition.value, YES);
    assert_eq!(condition.supporting_sources, 1);
    assert_eq!(condition.differences, vec![]);
    assert_eq!(condition.last_confirmed_on, date!(2026 - 04 - 01));
}

#[test]
fn of_two_claims_of_one_source_on_one_date_the_later_recorded_counts() {
    let day = date!(2026 - 04 - 01);
    let mut first = claim(NO, day, Method::OfficialDataset, 1);
    first.recorded_at = datetime!(2026-04-02 09:00 UTC);
    let mut second = claim(YES, day, Method::OfficialDataset, 1);
    second.recorded_at = datetime!(2026-04-03 09:00 UTC);
    assert_eq!(read(&[first.clone(), second.clone()]).value, YES);
    assert_eq!(read(&[second, first]).value, YES);
}

#[test]
fn a_later_declaration_does_not_replace_what_somebody_saw() {
    // Somebody found no accessible toilet in March. A dataset published in
    // October says there is one. That may be a repair, or stale data: it is
    // a dispute until somebody checks, and the sighting still leads.
    let condition = read(&[
        claim(NO, date!(2026 - 03 - 10), Method::OnSite, 1),
        claim(YES, date!(2026 - 10 - 01), Method::OfficialDataset, 2),
    ]);
    assert_eq!(condition.value, NO);
    assert_eq!(condition.agreement, Agreement::Disputed);
    assert_eq!(condition.last_confirmed_on, date!(2026 - 03 - 10));
    assert_eq!(condition.supporting_sources, 1);
    assert_eq!(condition.methods, methods(&[Method::OnSite]));
    assert_eq!(
        condition.differences,
        vec![Difference {
            value: YES,
            date: date!(2026 - 10 - 01),
            method: Method::OfficialDataset,
            standing: Standing::Current,
        }]
    );
}

#[test]
fn a_sighting_overtakes_an_earlier_declaration() {
    let condition = read(&[
        claim(YES, date!(2026 - 04 - 01), Method::OfficialDataset, 1),
        claim(NO, date!(2026 - 04 - 02), Method::OnSite, 2),
    ]);
    assert_eq!(condition.value, NO);
    assert_eq!(condition.agreement, Agreement::Agreed);
    assert_eq!(
        condition.differences,
        vec![Difference {
            value: YES,
            date: date!(2026 - 04 - 01),
            method: Method::OfficialDataset,
            standing: Standing::Earlier,
        }]
    );
}

#[test]
fn a_declaration_of_the_same_day_as_a_sighting_is_overtaken_by_it() {
    let day = date!(2026 - 04 - 01);
    let condition = read(&[
        claim(YES, day, Method::OwnerStatement, 1),
        claim(NO, day, Method::OnSite, 2),
    ]);
    assert_eq!(condition.value, NO);
    assert_eq!(condition.agreement, Agreement::Agreed);
    assert_eq!(condition.differences[0].standing, Standing::Earlier);
}

#[test]
fn sightings_that_differ_within_the_window_are_a_dispute() {
    let condition = read(&[
        claim(YES, date!(2026 - 05 - 01), Method::OnSite, 1),
        claim(NO, date!(2026 - 06 - 30), Method::OnSite, 2),
    ]);
    assert_eq!(condition.value, NO);
    assert_eq!(condition.agreement, Agreement::Disputed);
    assert_eq!(condition.differences[0].standing, Standing::Current);
    assert_eq!(condition.differences[0].date, date!(2026 - 05 - 01));
}

#[test]
fn sightings_that_differ_beyond_the_window_are_a_change() {
    // Sixty-one days apart: the place may have been repaired in between.
    let condition = read(&[
        claim(YES, date!(2026 - 04 - 30), Method::OnSite, 1),
        claim(NO, date!(2026 - 06 - 30), Method::OnSite, 2),
    ]);
    assert_eq!(condition.value, NO);
    assert_eq!(condition.agreement, Agreement::Agreed);
    assert_eq!(
        condition.differences,
        vec![Difference {
            value: YES,
            date: date!(2026 - 04 - 30),
            method: Method::OnSite,
            standing: Standing::Earlier,
        }]
    );
}

#[test]
fn sightings_of_one_day_that_differ_are_a_dispute_and_the_later_recorded_leads() {
    let day = date!(2026 - 06 - 30);
    let mut morning = claim(YES, day, Method::OnSite, 1);
    morning.recorded_at = datetime!(2026-06-30 09:00 UTC);
    let mut evening = claim(NO, day, Method::StewardCheck, 2);
    evening.recorded_at = datetime!(2026-06-30 18:00 UTC);
    let condition = read(&[evening, morning]);
    assert_eq!(condition.value, NO);
    assert_eq!(condition.agreement, Agreement::Disputed);
    assert_eq!(condition.methods, methods(&[Method::StewardCheck]));
}

#[test]
fn a_sighting_that_is_no_longer_live_cannot_lead() {
    // Seen in 2019; a dataset of 2026 says otherwise. The sighting is far
    // older than a year before the newest claim, so it is history.
    let condition = read(&[
        claim(NO, date!(2019 - 05 - 01), Method::OnSite, 1),
        claim(YES, date!(2026 - 04 - 01), Method::OfficialDataset, 2),
    ]);
    assert_eq!(condition.value, YES);
    assert_eq!(condition.agreement, Agreement::Agreed);
    assert_eq!(condition.supporting_sources, 1);
    assert_eq!(
        condition.differences,
        vec![Difference {
            value: NO,
            date: date!(2019 - 05 - 01),
            method: Method::OnSite,
            standing: Standing::Earlier,
        }]
    );
}

#[test]
fn a_claim_is_live_on_the_last_fresh_day_and_past_the_day_after() {
    let newest = claim(YES, date!(2026 - 04 - 01), Method::OfficialDataset, 2);
    let on_the_limit = claim(NO, date!(2025 - 04 - 01), Method::OnSite, 1);
    let condition = read(&[on_the_limit, newest.clone()]);
    assert_eq!(
        condition.value, NO,
        "a sighting exactly 365 days older is still live and leads"
    );
    assert_eq!(condition.agreement, Agreement::Disputed);

    let beyond_the_limit = claim(NO, date!(2025 - 03 - 31), Method::OnSite, 1);
    let condition = read(&[beyond_the_limit, newest]);
    assert_eq!(condition.value, YES);
    assert_eq!(condition.agreement, Agreement::Agreed);
}

#[test]
fn declarations_alone_are_compared_by_the_window_too() {
    let within = read(&[
        claim(YES, date!(2026 - 03 - 01), Method::OfficialDataset, 1),
        claim(NO, date!(2026 - 04 - 01), Method::OwnerStatement, 2),
    ]);
    assert_eq!(within.value, NO);
    assert_eq!(within.agreement, Agreement::Disputed);

    let beyond = read(&[
        claim(YES, date!(2025 - 10 - 01), Method::OfficialDataset, 1),
        claim(NO, date!(2026 - 04 - 01), Method::OwnerStatement, 2),
    ]);
    assert_eq!(beyond.value, NO);
    assert_eq!(beyond.agreement, Agreement::Agreed);
    assert_eq!(beyond.differences[0].standing, Standing::Earlier);
}

#[test]
fn a_later_declaration_that_agrees_confirms_the_sighting() {
    let condition = read(&[
        claim(YES, date!(2026 - 03 - 10), Method::OnSite, 1),
        claim(YES, date!(2026 - 10 - 01), Method::OfficialDataset, 2),
    ]);
    assert_eq!(condition.agreement, Agreement::Agreed);
    assert_eq!(condition.supporting_sources, 2);
    assert_eq!(condition.last_confirmed_on, date!(2026 - 10 - 01));
    assert_eq!(
        condition.methods,
        methods(&[Method::OnSite, Method::OfficialDataset])
    );
}

#[test]
fn a_past_claim_that_agrees_is_not_counted_as_support() {
    let condition = read(&[
        claim(YES, date!(2020 - 01 - 01), Method::OnSite, 1),
        claim(YES, date!(2026 - 04 - 01), Method::OfficialDataset, 2),
    ]);
    assert_eq!(condition.supporting_sources, 1);
    assert_eq!(condition.methods, methods(&[Method::OfficialDataset]));
    assert_eq!(condition.differences, vec![]);
}

#[test]
fn every_current_difference_is_listed_and_only_the_most_recent_earlier_one() {
    let condition = read(&[
        claim(NO, date!(2026 - 06 - 30), Method::OnSite, 1),
        // Current: two sightings within the window, and a later declaration.
        claim(YES, date!(2026 - 06 - 01), Method::OnSite, 2),
        claim(YES, date!(2026 - 06 - 20), Method::StewardCheck, 3),
        claim(YES, date!(2026 - 09 - 01), Method::OwnerStatement, 4),
        // Earlier: a sighting beyond the window, and declarations before the sighting.
        claim(YES, date!(2026 - 01 - 05), Method::OnSite, 5),
        claim(YES, date!(2026 - 04 - 01), Method::OfficialDataset, 6),
        claim(YES, date!(2019 - 04 - 01), Method::OfficialDataset, 7),
    ]);
    assert_eq!(condition.value, NO);
    assert_eq!(condition.agreement, Agreement::Disputed);
    let listed: Vec<_> = condition
        .differences
        .iter()
        .map(|d| (d.date, d.standing))
        .collect();
    assert_eq!(
        listed,
        vec![
            (date!(2026 - 09 - 01), Standing::Current),
            (date!(2026 - 06 - 20), Standing::Current),
            (date!(2026 - 06 - 01), Standing::Current),
            (date!(2026 - 04 - 01), Standing::Earlier),
        ]
    );
}

#[test]
fn measurements_within_the_tolerance_support_each_other() {
    let width = ValueType::Quantity {
        unit: Unit::Millimeter,
        tolerance: 20,
    };
    let measured = |millimeters, day, source_number| {
        claim(
            AttributeValue::Quantity(millimeters),
            day,
            Method::OnSite,
            source_number,
        )
    };
    let condition = derive(
        &width,
        POLICY,
        &[
            measured(850, date!(2026 - 06 - 30), 1),
            measured(865, date!(2026 - 06 - 10), 2),
            measured(900, date!(2026 - 06 - 20), 3),
        ],
    )
    .unwrap();
    assert_eq!(condition.value, AttributeValue::Quantity(850));
    assert_eq!(condition.supporting_sources, 2);
    assert_eq!(condition.agreement, Agreement::Disputed);
    assert_eq!(condition.differences.len(), 1);
    assert_eq!(
        condition.differences[0].value,
        AttributeValue::Quantity(900)
    );
}

#[test]
fn a_condition_is_current_through_its_last_fresh_day_and_stale_after() {
    let condition = read(&[claim(
        YES,
        date!(2026 - 04 - 01),
        Method::OfficialDataset,
        1,
    )]);
    assert_eq!(
        condition.freshness(date!(2026 - 04 - 01)),
        Freshness::Current
    );
    assert_eq!(
        condition.freshness(date!(2027 - 04 - 01)),
        Freshness::Current
    );
    assert_eq!(condition.freshness(date!(2027 - 04 - 02)), Freshness::Stale);
}

#[test]
fn dates_at_the_ends_of_the_calendar_do_not_overflow() {
    let earliest = read(&[claim(YES, Date::MIN, Method::OnSite, 1)]);
    assert_eq!(earliest.last_confirmed_on, Date::MIN);
    let mut last = claim(YES, Date::MAX, Method::OnSite, 1);
    last.recorded_at = OffsetDateTime::UNIX_EPOCH;
    let latest = read(&[last]);
    assert_eq!(latest.fresh_until, Date::MAX);
    assert_eq!(latest.freshness(Date::MAX), Freshness::Current);
}

// --- properties ---------------------------------------------------------

fn any_claim() -> impl Strategy<Value = Claim> {
    (
        any::<bool>(),
        0_i64..900,
        0_usize..Method::ALL.len(),
        1_u128..=5,
        0_i64..5_000,
    )
        .prop_map(|(value, day, method, source_number, second)| Claim {
            value: AttributeValue::Boolean(value),
            date: date!(2024 - 01 - 01) + Duration::days(day),
            method: Method::ALL[method],
            independence: source(source_number),
            recorded_at: datetime!(2024-01-01 00:00 UTC) + Duration::seconds(second),
        })
}

fn claims() -> impl Strategy<Value = Vec<Claim>> {
    prop::collection::vec(any_claim(), 0..9)
}

proptest! {
    #[test]
    fn the_order_of_the_claims_does_not_matter(
        (original, shuffled) in claims().prop_flat_map(|claims| {
            let shuffled = Just(claims.clone()).prop_shuffle();
            (Just(claims), shuffled)
        })
    ) {
        prop_assert_eq!(
            derive(&ValueType::Boolean, POLICY, &original),
            derive(&ValueType::Boolean, POLICY, &shuffled)
        );
    }

    #[test]
    fn a_condition_exists_exactly_when_there_is_a_claim(claims in claims()) {
        prop_assert_eq!(derive(&ValueType::Boolean, POLICY, &claims).is_some(), !claims.is_empty());
    }

    #[test]
    fn a_condition_is_consistent_with_its_claims(claims in claims()) {
        let Some(condition) = derive(&ValueType::Boolean, POLICY, &claims) else {
            return Ok(());
        };
        let sources: BTreeSet<_> = claims.iter().map(|claim| claim.independence).collect();
        let newest = claims.iter().map(|claim| claim.date).max().unwrap();

        prop_assert!(claims.iter().any(|claim| claim.value == condition.value));
        prop_assert!(condition.supporting_sources >= 1);
        prop_assert!(condition.supporting_sources as usize <= sources.len());
        prop_assert!(!condition.methods.is_empty());
        prop_assert!(condition.last_confirmed_on <= newest);
        prop_assert_eq!(condition.fresh_until, condition.last_confirmed_on + Duration::days(365));

        // A source has one voice: supporters and differences never outnumber the sources.
        prop_assert!(condition.supporting_sources as usize + condition.differences.len() <= sources.len());
        for difference in &condition.differences {
            prop_assert_ne!(&difference.value, &condition.value);
        }

        // Disputed means exactly that a current difference exists.
        let current = condition.differences.iter().filter(|d| d.standing == Standing::Current).count();
        let earlier = condition.differences.len() - current;
        prop_assert_eq!(condition.agreement == Agreement::Disputed, current > 0);
        prop_assert!(earlier <= 1);
        prop_assert!(condition.differences.is_sorted_by_key(|difference| difference.standing));
    }

    #[test]
    fn claims_that_all_say_the_same_are_never_disputed(claims in claims(), value in any::<bool>()) {
        let unanimous: Vec<_> = claims
            .into_iter()
            .map(|claim| Claim { value: AttributeValue::Boolean(value), ..claim })
            .collect();
        if let Some(condition) = derive(&ValueType::Boolean, POLICY, &unanimous) {
            prop_assert_eq!(condition.value, AttributeValue::Boolean(value));
            prop_assert_eq!(condition.agreement, Agreement::Agreed);
            prop_assert!(condition.differences.is_empty());
        }
    }

    #[test]
    fn a_live_sighting_always_leads_over_declarations(claims in claims()) {
        // Give every claim its own source, so that each one is a voice.
        let voices: Vec<_> = claims
            .into_iter()
            .enumerate()
            .map(|(index, claim)| Claim { independence: source(100 + index as u128), ..claim })
            .collect();
        let Some(condition) = derive(&ValueType::Boolean, POLICY, &voices) else {
            return Ok(());
        };
        let newest = voices.iter().map(|claim| claim.date).max().unwrap();
        let live_sightings: Vec<_> = voices
            .iter()
            .filter(|claim| claim.method.basis() == crate::observation::Basis::Sighting)
            .filter(|claim| claim.date >= newest - Duration::days(365))
            .collect();
        if let Some(latest) = live_sightings.iter().map(|claim| claim.date).max() {
            prop_assert!(
                live_sightings.iter().any(|claim| claim.date == latest && claim.value == condition.value),
                "the leading value must be that of a latest live sighting"
            );
        }
    }

    #[test]
    fn a_new_source_that_agrees_on_the_newest_date_adds_support_and_no_dispute(claims in claims()) {
        let Some(before) = derive(&ValueType::Boolean, POLICY, &claims) else {
            return Ok(());
        };
        let newest = claims.iter().map(|claim| claim.date).max().unwrap();
        let mut extended = claims.clone();
        extended.push(Claim {
            value: before.value.clone(),
            date: newest,
            method: Method::OfficialDataset,
            independence: source(999),
            recorded_at: datetime!(2023-01-01 00:00 UTC),
        });
        let after = derive(&ValueType::Boolean, POLICY, &extended).unwrap();
        prop_assert_eq!(&after.value, &before.value);
        prop_assert_eq!(after.supporting_sources, before.supporting_sources + 1);
        if before.agreement == Agreement::Agreed {
            prop_assert_eq!(after.agreement, Agreement::Agreed);
        }
    }
}
