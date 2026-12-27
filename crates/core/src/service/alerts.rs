//! Rules that decide what is announced.

use super::StatsService;
use crate::domain::{AlertRule, AlertRuleDraft};
use crate::error::{CoreError, CoreResult};
use crate::storage::{alerts, mods};
use crate::validation;

impl StatsService {
    pub async fn alert_rules(&self) -> CoreResult<Vec<AlertRule>> {
        self.read_tracked(alerts::list).await
    }

    /// Creates the rule when `id` is `None`, replaces it otherwise.
    pub async fn save_alert_rule(
        &self,
        id: Option<i64>,
        draft: AlertRuleDraft,
    ) -> CoreResult<AlertRule> {
        validation::alert_trigger(&draft.trigger)?;
        self.write_tracked(move |tx| {
            let reference = match &draft.mod_uid {
                Some(uid) => Some(
                    mods::reference(tx, uid)?.ok_or_else(|| CoreError::ModNotFound(uid.clone()))?,
                ),
                None => None,
            };
            let id = match id {
                Some(id) => {
                    alerts::replace(tx, id, &draft)?;
                    id
                }
                None => alerts::insert(tx, &draft)?,
            };
            Ok(AlertRule {
                id,
                reference,
                trigger: draft.trigger,
                enabled: draft.enabled,
            })
        })
        .await
    }

    pub async fn delete_alert_rule(&self, id: i64) -> CoreResult<()> {
        self.write_tracked(move |tx| alerts::delete(tx, id)).await
    }
}
