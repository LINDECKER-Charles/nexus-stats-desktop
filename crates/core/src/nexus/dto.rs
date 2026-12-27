//! Shapes of the GraphQL answers and their conversion to domain types.

use jiff::Timestamp;
use serde::{Deserialize, Deserializer, de};

use super::links::profile_url;
use super::{EndorsementPage, MonthlyPage, RemoteEndorsement, RemoteMod, RemoteVideo};
use crate::domain::{Account, MonthPoint};

#[derive(Debug, Deserialize)]
pub struct Envelope<T> {
    // `Option` already defaults to `None` when the field is missing.
    pub data: Option<T>,
    pub errors: Option<Vec<GraphQlError>>,
}

#[derive(Debug, Deserialize)]
pub struct GraphQlError {
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct AccountData {
    pub account: Option<User>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    name: String,
    member_id: u32,
    avatar: Option<String>,
    mod_count: u32,
    #[serde(deserialize_with = "integer")]
    unique_mod_downloads: u64,
    kudos: i64,
    #[serde(deserialize_with = "integer")]
    views: u64,
}

impl From<User> for Account {
    fn from(user: User) -> Self {
        Self {
            member_id: user.member_id,
            profile_url: profile_url(&user.name),
            name: user.name,
            avatar_url: user.avatar.unwrap_or_default(),
            public_mod_count: user.mod_count,
            unique_downloads: user.unique_mod_downloads,
            kudos: u32::try_from(user.kudos.max(0)).unwrap_or(u32::MAX),
            profile_views: u32::try_from(user.views).unwrap_or(u32::MAX),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ModsData {
    pub mods: ModsPage,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModsPage {
    pub total_count: usize,
    pub nodes: Vec<ModNode>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModNode {
    uid: String,
    mod_id: u32,
    name: String,
    version: Option<String>,
    #[serde(deserialize_with = "integer")]
    downloads: u64,
    endorsements: u32,
    adult_content: Option<bool>,
    created_at: Timestamp,
    updated_at: Timestamp,
    thumbnail_url: Option<String>,
    picture_url: Option<String>,
    mod_category: Option<Category>,
    game: Game,
}

#[derive(Debug, Deserialize)]
struct Category {
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Game {
    name: String,
    domain_name: String,
}

impl From<ModNode> for RemoteMod {
    fn from(node: ModNode) -> Self {
        Self {
            uid: node.uid,
            mod_id: node.mod_id,
            name: node.name,
            game_name: node.game.name,
            game_domain: node.game.domain_name,
            category: node.mod_category.map(|category| category.name),
            version: node.version.unwrap_or_default(),
            thumbnail_url: filled(node.thumbnail_url).or_else(|| filled(node.picture_url)),
            adult_content: node.adult_content.unwrap_or_default(),
            created_at: node.created_at,
            updated_at: node.updated_at,
            downloads: node.downloads,
            endorsements: node.endorsements,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct MonthlyData {
    pub user: Option<MonthlyUser>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyUser {
    pub mod_analytics_by_month: MonthNodes,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthNodes {
    nodes: Vec<MonthNode>,
    page_info: MonthPageInfo,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MonthPageInfo {
    /// Pages go from the latest month to the oldest.
    has_next_page: bool,
}

impl From<MonthNodes> for MonthlyPage {
    fn from(page: MonthNodes) -> Self {
        let mut months: Vec<MonthPoint> = page.nodes.into_iter().map(MonthPoint::from).collect();
        months.sort_by_key(|point| (point.year, point.month));
        Self {
            months,
            has_older: page.page_info.has_next_page,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthNode {
    month: u32,
    year: i32,
    #[serde(deserialize_with = "integer")]
    total_downloads: u64,
    #[serde(deserialize_with = "integer")]
    unique_downloads: u64,
}

impl From<MonthNode> for MonthPoint {
    fn from(node: MonthNode) -> Self {
        Self {
            year: node.year,
            month: node.month,
            downloads: node.total_downloads,
            unique_downloads: node.unique_downloads,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndorsersData {
    pub mod_endorsers: EndorserPage,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndorserPage {
    pub edges: Vec<EndorserEdge>,
    pub page_info: PageInfo,
}

impl From<EndorserPage> for EndorsementPage {
    fn from(page: EndorserPage) -> Self {
        let info = page.page_info;
        Self {
            oldest_at: page.edges.iter().map(|edge| edge.endorsed_at).min(),
            older: info.start_cursor.filter(|_| info.has_previous_page),
            items: page
                .edges
                .into_iter()
                .filter_map(EndorserEdge::into_endorsement)
                .collect(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub has_next_page: bool,
    pub has_previous_page: bool,
    pub start_cursor: Option<String>,
    pub end_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndorserEdge {
    endorsed_at: Timestamp,
    /// Missing when the member's account no longer exists.
    node: Option<Member>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    name: String,
    #[serde(rename = "memberId")]
    id: u32,
    avatar: Option<String>,
}

impl EndorserEdge {
    pub fn into_endorsement(self) -> Option<RemoteEndorsement> {
        let member = self.node?;
        Some(RemoteEndorsement {
            member_id: member.id,
            member_name: member.name,
            member_avatar_url: filled(member.avatar),
            endorsed_at: self.endorsed_at,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalVideoData {
    pub external_video: VideoNode,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoNode {
    title: String,
    thumbnail_url: Option<String>,
}

impl From<VideoNode> for RemoteVideo {
    fn from(node: VideoNode) -> Self {
        Self {
            title: node.title,
            thumbnail_url: filled(node.thumbnail_url),
        }
    }
}

fn filled(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.is_empty())
}

/// Nexus Mods serialises `BigInt` as a string and `Int` as a number, and may move a counter from
/// one to the other as it grows.
fn integer<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Integer {
        Number(u64),
        Text(String),
    }
    match Integer::deserialize(deserializer)? {
        Integer::Number(value) => Ok(value),
        Integer::Text(text) => text.parse().map_err(de::Error::custom),
    }
}
