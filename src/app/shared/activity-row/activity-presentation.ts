import { mdiBell, mdiThumbUp, mdiUpdate, mdiUpload } from '@mdi/js';

import type { TranslationKey } from '../../core/i18n/translation-key';
import type { ActivityKind } from '../../core/ipc/bindings/ActivityKind';
import type { AlertTrigger } from '../../core/ipc/bindings/AlertTrigger';

export function activityIcon(kind: ActivityKind): string {
  switch (kind.type) {
    case 'endorsement':
      return mdiThumbUp;
    case 'modPublished':
      return mdiUpload;
    case 'modUpdated':
      return mdiUpdate;
    case 'alertTriggered':
      return mdiBell;
  }
}

function alertKey(trigger: AlertTrigger): TranslationKey {
  return trigger.type === 'newEndorsement'
    ? 'activity.alert.newEndorsement'
    : `activity.alert.${trigger.type}.${trigger.metric}`;
}

export function activityKey(kind: ActivityKind): TranslationKey {
  switch (kind.type) {
    case 'endorsement':
      return 'activity.endorsed';
    case 'modPublished':
      return 'activity.published';
    case 'modUpdated':
      return 'activity.updated';
    case 'alertTriggered':
      return alertKey(kind.trigger);
  }
}
