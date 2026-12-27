//! Tokens accepted at the moment, only ever in memory, and how long they are used.

use jiff::{SignedDuration, Timestamp};

use super::vault::LongToken;
use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

/// A token must not expire on its way.
const MARGIN: SignedDuration = SignedDuration::from_mins(1);
/// Instagram renews a token once a day at most, and not before that age.
const DAY: SignedDuration = SignedDuration::from_hours(24);
const INSTAGRAM_LIFETIME: SignedDuration = SignedDuration::from_hours(60 * 24);

#[derive(Debug)]
pub(super) struct Live {
    pub token: Secret,
    from: Timestamp,
    until: Timestamp,
}

impl Live {
    pub fn new(token: Secret, from: Timestamp, lasts: SignedDuration) -> CoreResult<Self> {
        Ok(Self {
            token,
            from,
            until: after(from, lasts)?,
        })
    }

    /// A clock put back says nothing about the age of the token.
    pub fn is_valid(&self, now: Timestamp) -> bool {
        self.from <= now && self.until.duration_since(now) > MARGIN
    }
}

impl LongToken {
    /// Its real age is unknown until it is renewed.
    pub fn given(token: Secret, now: Timestamp) -> CoreResult<Self> {
        Self::renewed(token, now, INSTAGRAM_LIFETIME)
    }

    pub fn renewed(token: Secret, now: Timestamp, lasts: SignedDuration) -> CoreResult<Self> {
        Ok(Self {
            token,
            renewed_at: now,
            expires_at: after(now, lasts)?,
        })
    }

    pub fn is_expired(&self, now: Timestamp) -> bool {
        now >= self.expires_at
    }

    pub fn is_due(&self, now: Timestamp) -> bool {
        self.age(now) >= DAY
    }

    /// Used until it is worth trying to renew it.
    pub fn live(&self, now: Timestamp) -> CoreResult<Live> {
        let wait = if self.is_due(now) {
            DAY
        } else {
            DAY - self.age(now)
        };
        let left = self.expires_at.duration_since(now);
        Live::new(self.token.clone(), now, wait.min(left))
    }

    fn age(&self, now: Timestamp) -> SignedDuration {
        now.duration_since(self.renewed_at)
            .max(SignedDuration::ZERO)
    }
}

fn after(from: Timestamp, lasts: SignedDuration) -> CoreResult<Timestamp> {
    from.checked_add(lasts)
        .map_err(|_| CoreError::PlatformUnavailable("unexpected lifetime of a token".to_owned()))
}
