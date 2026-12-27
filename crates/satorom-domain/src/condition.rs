//! Conditions: what the observations of one attribute of one place say when
//! they are read together.
//!
//! A condition is an interpretation, and it is made by rules that a reader
//! can follow. It names one leading value and says plainly what stands
//! against it. It is not a score: nothing is weighted, averaged or ranked.
//!
//! The rules, in the order in which [`derive()`] applies them:
//!
//! 1. **One voice per source.** Of all the claims of one independent source,
//!    only its latest counts. A source that repeats itself does not confirm
//!    itself.
//! 2. **What is live.** The newest claim sets the reference date. A claim is
//!    *live* while it is no older than the reference date minus the number of
//!    fresh days of the attribute. Older claims are *past*: they can only be
//!    history.
//! 3. **Seeing leads.** The leading claim is the latest live sighting. Only
//!    when nobody has been there does the latest live declaration lead. A
//!    declaration never silently replaces what somebody saw.
//! 4. **Differences are current or earlier.**
//!    * A live sighting that differs from the leading sighting is a *current*
//!      difference when it lies within the dispute window before it, and an
//!      *earlier* one otherwise: the place may have changed in between.
//!    * A live declaration that differs from the leading sighting is
//!      *current* when it was made after the sighting, since it may announce
//!      a change that nobody has confirmed yet, and *earlier* otherwise.
//!    * Among declarations alone, the dispute window decides in the same way.
//!    * A past claim that differs is always *earlier*.
//! 5. **Disputed means a current difference exists.** Nothing else does.
//!
//! The condition does not depend on the day on which it is derived. Whether
//! it has gone stale is a separate question, answered by
//! [`Condition::freshness`] for a given day.

use std::collections::{BTreeMap, BTreeSet};

use time::{Date, Duration, OffsetDateTime};
use uuid::Uuid;

use crate::observation::{Basis, Method};
use crate::value::{AttributeValue, ValueType};
use crate::vocabulary::RecencyPolicy;

#[cfg(test)]
mod tests;

/// One statement about one attribute of one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    /// What is stated.
    pub value: AttributeValue,
    /// The date of the statement.
    pub date: Date,
    /// How the statement was established.
    pub method: Method,
    /// Who stands behind it: the unit of independence.
    pub independence: Uuid,
    /// When the statement entered the platform. It orders statements of the
    /// same date.
    pub recorded_at: OffsetDateTime,
}

impl Claim {
    /// The order in which claims are compared: by date, then by the time of
    /// recording, then by the rest so that the order is total.
    fn order(&self) -> (Date, OffsetDateTime, &AttributeValue, Method, Uuid) {
        (
            self.date,
            self.recorded_at,
            &self.value,
            self.method,
            self.independence,
        )
    }
}

/// Whether the current statements agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Agreement {
    /// Nothing current stands against the leading value.
    Agreed,
    /// A current statement says otherwise. Somebody needs to check.
    Disputed,
}

/// How a differing statement relates to the leading one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Standing {
    /// It stands against the leading value now.
    Current,
    /// It was said before and has been overtaken. The place may have changed.
    Earlier,
}

/// A statement that differs from the leading value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// What it states.
    pub value: AttributeValue,
    /// The date of the statement.
    pub date: Date,
    /// How it was established.
    pub method: Method,
    /// How it relates to the leading statement.
    pub standing: Standing,
}

/// Whether a condition can still be relied on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Freshness {
    /// The leading value was confirmed recently enough.
    Current,
    /// Nobody has confirmed the leading value for too long. It may be out of date.
    Stale,
}

/// What the observations of one attribute of one place say together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    /// The leading value.
    pub value: AttributeValue,
    /// Whether the current statements agree on it.
    pub agreement: Agreement,
    /// The latest date on which a live statement supports the leading value.
    pub last_confirmed_on: Date,
    /// The last day on which the condition counts as current.
    pub fresh_until: Date,
    /// The number of independent sources whose live statement supports the
    /// leading value. At least one.
    pub supporting_sources: u32,
    /// The methods by which the supporting statements were established.
    pub methods: BTreeSet<Method>,
    /// The statements that differ: every current one, and the most recent
    /// earlier one. Current ones come first.
    pub differences: Vec<Difference>,
}

impl Condition {
    /// Whether the condition can still be relied on on the given day.
    #[must_use]
    pub fn freshness(&self, today: Date) -> Freshness {
        if today > self.fresh_until {
            Freshness::Stale
        } else {
            Freshness::Current
        }
    }
}

/// Reads the claims about one attribute of one place together.
///
/// Returns `None` when there is no claim. The result does not depend on the
/// order of the claims.
#[must_use]
pub fn derive(
    value_type: &ValueType,
    policy: RecencyPolicy,
    claims: &[Claim],
) -> Option<Condition> {
    // 1. One voice per source: its latest claim.
    let mut voices: BTreeMap<Uuid, &Claim> = BTreeMap::new();
    for claim in claims {
        voices
            .entry(claim.independence)
            .and_modify(|latest| {
                if claim.order() > latest.order() {
                    *latest = claim;
                }
            })
            .or_insert(claim);
    }

    // 2. What is live.
    let reference = voices.values().map(|claim| claim.date).max()?;
    let fresh = Duration::days(i64::from(policy.fresh_days));
    let window = Duration::days(i64::from(policy.dispute_window_days));
    let is_live = |claim: &Claim| match reference.checked_sub(fresh) {
        Some(limit) => claim.date >= limit,
        None => true,
    };

    // 3. Seeing leads.
    let latest_of = |basis: Basis| {
        voices
            .values()
            .filter(|claim| is_live(claim) && claim.method.basis() == basis)
            .max_by(|left, right| left.order().cmp(&right.order()))
            .copied()
    };
    let leading = latest_of(Basis::Sighting).or_else(|| latest_of(Basis::Declaration))?;
    let within_window = |claim: &Claim| match leading.date.checked_sub(window) {
        Some(limit) => claim.date >= limit,
        None => true,
    };

    // 4. Supporters and differences.
    let mut last_confirmed_on = leading.date;
    let mut supporting_sources = 0_u32;
    let mut methods = BTreeSet::new();
    let mut current = Vec::new();
    let mut earlier: Option<&Claim> = None;
    for &claim in voices.values() {
        let live = is_live(claim);
        if value_type.agree(&leading.value, &claim.value) {
            if live {
                supporting_sources = supporting_sources.saturating_add(1);
                methods.insert(claim.method);
                last_confirmed_on = last_confirmed_on.max(claim.date);
            }
            continue;
        }
        let stands_now = live
            && match (leading.method.basis(), claim.method.basis()) {
                (Basis::Sighting, Basis::Declaration) => claim.date > leading.date,
                (Basis::Sighting, Basis::Sighting) | (Basis::Declaration, Basis::Declaration) => {
                    within_window(claim)
                }
                // A declaration leads only when no sighting is live.
                (Basis::Declaration, Basis::Sighting) => false,
            };
        if stands_now {
            current.push(claim);
        } else if earlier.is_none_or(|kept| claim.order() > kept.order()) {
            earlier = Some(claim);
        }
    }

    // 5. Disputed means that a current difference exists.
    let agreement = if current.is_empty() {
        Agreement::Agreed
    } else {
        Agreement::Disputed
    };
    current.sort_by(|left, right| right.order().cmp(&left.order()));
    let difference = |claim: &Claim, standing| Difference {
        value: claim.value.clone(),
        date: claim.date,
        method: claim.method,
        standing,
    };
    let differences = current
        .into_iter()
        .map(|claim| difference(claim, Standing::Current))
        .chain(earlier.map(|claim| difference(claim, Standing::Earlier)))
        .collect();

    Some(Condition {
        value: leading.value.clone(),
        agreement,
        last_confirmed_on,
        fresh_until: last_confirmed_on.checked_add(fresh).unwrap_or(Date::MAX),
        supporting_sources,
        methods,
        differences,
    })
}
