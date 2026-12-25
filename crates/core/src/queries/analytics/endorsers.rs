//! Members behind the endorsements.

use std::cmp::Reverse;
use std::collections::HashMap;

use jiff::Timestamp;
use rusqlite::Connection;

use super::endorsements::Given;
use super::scope::Scope;
use crate::domain::{EndorserStats, LoyalMember};
use crate::error::CoreResult;
use crate::nexus::profile_url;
use crate::storage::convert::to_json;

const MAX_MEMBERS: usize = 10;

/// A member endorses a mod once: the number of endorsements is the number of mods.
struct Member {
    id: u32,
    mods: u32,
    last_mod: usize,
    last_endorsed_at: Timestamp,
}

/// `given` is `None` when the endorsements of the period are not known.
pub fn stats(
    conn: &Connection,
    scope: &Scope,
    given: Option<&[Given]>,
) -> CoreResult<EndorserStats> {
    let Some(given) = given else {
        return Ok(EndorserStats {
            members: None,
            loyal_members: None,
            top: Vec::new(),
        });
    };
    let mut members: HashMap<u32, Member> = HashMap::new();
    for item in given {
        let member = members.entry(item.member_id).or_insert(Member {
            id: item.member_id,
            mods: 0,
            last_mod: item.mod_index,
            last_endorsed_at: item.at,
        });
        member.mods += 1;
        member.last_mod = item.mod_index;
        member.last_endorsed_at = item.at;
    }
    let count = |length: usize| Some(u32::try_from(length).unwrap_or(u32::MAX));
    let distinct = count(members.len());
    let mut loyal: Vec<Member> = members
        .into_values()
        .filter(|member| member.mods > 1)
        .collect();
    let loyal_members = count(loyal.len());
    loyal.sort_unstable_by_key(|member| {
        (Reverse((member.mods, member.last_endorsed_at)), member.id)
    });
    loyal.truncate(MAX_MEMBERS);
    Ok(EndorserStats {
        members: distinct,
        loyal_members,
        top: named(conn, scope, &loyal)?,
    })
}

/// Names come from the last endorsement of each member, the most recent one known.
fn named(conn: &Connection, scope: &Scope, members: &[Member]) -> CoreResult<Vec<LoyalMember>> {
    let keys: Vec<(&str, u32)> = members
        .iter()
        .map(|member| (scope.mods[member.last_mod].uid(), member.id))
        .collect();
    let mut statement = conn.prepare_cached(
        "SELECT e.member_name AS name, e.member_avatar_url AS avatar_url
         FROM json_each(?1) k CROSS JOIN endorsements e
             ON e.mod_uid = k.value ->> 0 AND e.member_id = k.value ->> 1
         ORDER BY k.key",
    )?;
    let identities = statement.query_map([to_json(&keys)?], |row| {
        Ok((row.get::<_, String>("name")?, row.get("avatar_url")?))
    })?;
    members
        .iter()
        .zip(identities)
        .map(|(member, identity)| {
            let (member_name, member_avatar_url) = identity?;
            Ok(LoyalMember {
                member_id: member.id,
                member_profile_url: profile_url(&member_name),
                member_name,
                member_avatar_url,
                mods: member.mods,
                last_endorsed_at: member.last_endorsed_at,
            })
        })
        .collect()
}
