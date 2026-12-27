use std::collections::HashSet;

use async_trait::async_trait;
use jiff::Timestamp;
use serde_json::{Value, json};

use super::dto::{
    AccountData, EndorserEdge, EndorserPage, EndorsersData, ExternalVideoData, ModsData,
    MonthlyData,
};
use super::transport::Transport;
use super::{
    EndorsementBatch, EndorsementPage, MONTHS_PER_PAGE, MonthlyPage, NexusApi, RemoteMod,
    RemoteVideo, queries,
};
use crate::domain::Account;
use crate::error::{CoreError, CoreResult};

const ENDPOINT: &str = "https://api.nexusmods.com/v2/graphql";
/// Nexus Mods caps a page of mods at 80 nodes and a page of endorsers at 100.
const MODS_PER_PAGE: usize = 80;
const ENDORSERS_PER_PAGE: u32 = 100;
/// Far above any real account: only stops a pagination that would never end.
const MAX_PAGES: usize = 500;

/// GraphQL client for `https://api.nexusmods.com/v2/graphql`.
pub struct NexusClient {
    transport: Transport,
}

impl NexusClient {
    /// `app_version` is sent with every request, as the API acceptable use policy requires.
    pub fn new(app_version: &str) -> CoreResult<Self> {
        Self::with_endpoint(app_version, ENDPOINT)
    }

    pub(super) fn with_endpoint(app_version: &str, endpoint: &str) -> CoreResult<Self> {
        Ok(Self {
            transport: Transport::new(app_version, endpoint)?,
        })
    }

    async fn account(&self, document: &str, variables: Value) -> CoreResult<Option<Account>> {
        let data: AccountData = self.transport.query(document, variables).await?;
        Ok(data.account.map(Account::from))
    }

    async fn endorsers(&self, document: &str, variables: Value) -> CoreResult<EndorserPage> {
        let data: EndorsersData = self.transport.query(document, variables).await?;
        Ok(data.mod_endorsers)
    }
}

#[async_trait]
impl NexusApi for NexusClient {
    async fn account_by_name(&self, name: &str) -> CoreResult<Option<Account>> {
        self.account(queries::ACCOUNT_BY_NAME, json!({ "name": name }))
            .await
    }

    async fn account_by_id(&self, member_id: u32) -> CoreResult<Option<Account>> {
        self.account(queries::ACCOUNT_BY_ID, json!({ "id": member_id }))
            .await
    }

    async fn mods_of(&self, member_id: u32) -> CoreResult<Vec<RemoteMod>> {
        let mut mods: Vec<RemoteMod> = Vec::new();
        let mut seen = HashSet::new();
        let mut offset = 0;
        for _ in 0..MAX_PAGES {
            let variables = json!({
                "memberId": member_id.to_string(),
                "offset": offset,
                "count": MODS_PER_PAGE,
            });
            let data: ModsData = self.transport.query(queries::MODS_OF, variables).await?;
            let page = data.mods;
            let received = page.nodes.len();
            offset += received;
            // A mod published meanwhile shifts the pages, so one can come twice.
            mods.extend(
                page.nodes
                    .into_iter()
                    .map(RemoteMod::from)
                    .filter(|remote| seen.insert(remote.uid.clone())),
            );
            if mods.len() >= page.total_count {
                return Ok(mods);
            }
            if received == 0 {
                break;
            }
        }
        // The caller archives what is missing: an incomplete list must not pass for a complete one.
        Err(CoreError::NexusUnavailable(
            "the list of mods is incomplete".to_owned(),
        ))
    }

    async fn monthly_downloads(&self, member_id: u32, page: u32) -> CoreResult<MonthlyPage> {
        let variables = json!({ "id": member_id, "page": page, "count": MONTHS_PER_PAGE });
        let data: MonthlyData = self
            .transport
            .query(queries::MONTHLY_DOWNLOADS, variables)
            .await?;
        // Nothing would be asked any more after an answer that passes for an empty history.
        data.user
            .map(|user| user.mod_analytics_by_month.into())
            .ok_or_else(|| {
                CoreError::NexusUnavailable("the months of an unknown member".to_owned())
            })
    }

    async fn latest_endorsements(
        &self,
        mod_uid: &str,
        since: Timestamp,
    ) -> CoreResult<EndorsementBatch> {
        let mut batch = EndorsementBatch::default();
        let mut before: Option<String> = None;
        // Pages go back in time while each page is in chronological order.
        for _ in 0..MAX_PAGES {
            let variables =
                json!({ "uid": mod_uid, "count": ENDORSERS_PER_PAGE, "before": before });
            let page = self
                .endorsers(queries::LATEST_ENDORSEMENTS, variables)
                .await?;
            batch.cursor = batch.cursor.or(page.page_info.end_cursor);
            for endorsement in page
                .edges
                .into_iter()
                .rev()
                .filter_map(EndorserEdge::into_endorsement)
            {
                if endorsement.endorsed_at < since {
                    batch.truncated = true;
                    break;
                }
                batch.items.push(endorsement);
            }
            if batch.truncated || !page.page_info.has_previous_page {
                batch.items.reverse();
                // The page that was cut has to be read again from its beginning.
                batch.history_cursor = before.filter(|_| batch.truncated);
                return Ok(batch);
            }
            before = Some(next_cursor(page.page_info.start_cursor, before.as_deref())?);
        }
        Err(endless_pagination())
    }

    async fn endorsements_after(
        &self,
        mod_uid: &str,
        cursor: &str,
    ) -> CoreResult<EndorsementBatch> {
        let mut items = Vec::new();
        let mut after = cursor.to_owned();
        for _ in 0..MAX_PAGES {
            let variables = json!({ "uid": mod_uid, "count": ENDORSERS_PER_PAGE, "after": after });
            let page = self
                .endorsers(queries::ENDORSEMENTS_AFTER, variables)
                .await?;
            items.extend(
                page.edges
                    .into_iter()
                    .filter_map(EndorserEdge::into_endorsement),
            );
            if !page.page_info.has_next_page {
                return Ok(EndorsementBatch {
                    items,
                    cursor: Some(page.page_info.end_cursor.unwrap_or(after)),
                    truncated: false,
                    history_cursor: None,
                });
            }
            after = next_cursor(page.page_info.end_cursor, Some(&after))?;
        }
        Err(endless_pagination())
    }

    async fn endorsements_before(
        &self,
        mod_uid: &str,
        cursor: Option<&str>,
    ) -> CoreResult<EndorsementPage> {
        let variables = json!({ "uid": mod_uid, "count": ENDORSERS_PER_PAGE, "before": cursor });
        let page = self
            .endorsers(queries::LATEST_ENDORSEMENTS, variables)
            .await?;
        if page.page_info.has_previous_page {
            next_cursor(page.page_info.start_cursor.clone(), cursor)?;
        }
        Ok(page.into())
    }

    async fn external_video(&self, url: &str) -> CoreResult<RemoteVideo> {
        let data: ExternalVideoData = self
            .transport
            .query(queries::EXTERNAL_VIDEO, json!({ "url": url }))
            .await?;
        Ok(data.external_video.into())
    }
}

fn next_cursor(next: Option<String>, current: Option<&str>) -> CoreResult<String> {
    next.filter(|next| Some(next.as_str()) != current)
        .ok_or_else(endless_pagination)
}

fn endless_pagination() -> CoreError {
    CoreError::NexusUnavailable("the pagination does not progress".to_owned())
}
