import { mdiBell, mdiPlayBoxMultiple, mdiThumbUp, mdiUpdate, mdiUpload } from '@mdi/js';

import type { TranslationKey } from '../../core/i18n/translation-key';
import type { ActivityItem } from '../../core/ipc/bindings/ActivityItem';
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
    case 'videoAlertTriggered':
      return mdiPlayBoxMultiple;
  }
}

function alertKey(trigger: AlertTrigger): TranslationKey {
  if (trigger.type === 'newEndorsement') {
    return 'activity.alert.newEndorsement';
  }
  return 'counter' in trigger
    ? `activity.video.${trigger.type}.${trigger.counter}`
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
    case 'videoAlertTriggered':
      return alertKey(kind.trigger);
  }
}

/** What an item is about: its full name, and the page that tells more. */
export interface ActivitySubject {
  readonly name: string;
  readonly route: readonly string[];
}

export function activitySubject(item: ActivityItem): ActivitySubject {
  return 'video' in item
    ? { name: item.video.title, route: ['/videos', String(item.video.id)] }
    : { name: item.mod.name, route: ['/mods', item.mod.uid] };
}
