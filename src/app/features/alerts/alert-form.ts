import type { TranslationKey } from '../../core/i18n/translation-key';
import type { AlertRule } from '../../core/ipc/bindings/AlertRule';
import type { AlertRuleDraft } from '../../core/ipc/bindings/AlertRuleDraft';
import type { AlertTrigger } from '../../core/ipc/bindings/AlertTrigger';
import type { Metric } from '../../core/ipc/bindings/Metric';
import type { ModOverview } from '../../core/ipc/bindings/ModOverview';
import type { VideoCounter } from '../../core/ipc/bindings/VideoCounter';

export type AlertType = AlertTrigger['type'];
export type AlertScope = 'all' | 'one';

/** What a rule watches, which follows from its type. */
export type AlertSubject = 'mods' | 'videos';

export const ALERT_TYPES: Readonly<Record<AlertSubject, readonly AlertType[]>> = {
  mods: ['newEndorsement', 'dailyGain', 'totalReached', 'milestone'],
  videos: ['videoActivity', 'videoTotalReached', 'videoMilestone'],
};
export const METRICS: readonly Metric[] = ['downloads', 'endorsements'];

/** What the form holds: every answer is kept while the user hesitates between types. */
export interface AlertForm {
  readonly scope: AlertScope;
  readonly modUid: string | null;
  readonly type: AlertType;
  readonly metric: Metric;
  readonly counter: VideoCounter;
  /** As typed. */
  readonly target: string;
}

export interface AlertFormErrors {
  readonly mod?: TranslationKey;
  readonly target?: TranslationKey;
}

export type AlertFormResult =
  | { readonly valid: true; readonly draft: AlertRuleDraft }
  | { readonly valid: false; readonly errors: AlertFormErrors };

const DEFAULT_FORM: AlertForm = {
  scope: 'all',
  modUid: null,
  type: 'dailyGain',
  metric: 'downloads',
  counter: 'comments',
  target: '50',
};

export function newAlertForm(modUid: string | null = null): AlertForm {
  return modUid === null ? DEFAULT_FORM : { ...DEFAULT_FORM, scope: 'one', modUid };
}

function targetOf(trigger: AlertTrigger): string {
  switch (trigger.type) {
    case 'dailyGain':
      return String(trigger.threshold);
    case 'totalReached':
    case 'videoTotalReached':
      return String(trigger.value);
    default:
      return DEFAULT_FORM.target;
  }
}

export function alertFormOf({ mod, trigger }: AlertRule): AlertForm {
  return {
    scope: mod ? 'one' : 'all',
    modUid: mod?.uid ?? null,
    type: trigger.type,
    metric: 'metric' in trigger ? trigger.metric : DEFAULT_FORM.metric,
    counter: 'counter' in trigger ? trigger.counter : DEFAULT_FORM.counter,
    target: targetOf(trigger),
  };
}

export function subjectOf(type: AlertType): AlertSubject {
  return ALERT_TYPES.videos.includes(type) ? 'videos' : 'mods';
}

export function hasMetric(type: AlertType): boolean {
  return type !== 'newEndorsement' && subjectOf(type) === 'mods';
}

export function hasTarget(type: AlertType): boolean {
  return type === 'dailyGain' || type === 'totalReached' || type === 'videoTotalReached';
}

/** A whole number above zero, thousands possibly separated by spaces; `null` otherwise. */
export function parseTarget(text: string): number | null {
  const digits = text.replace(/\s/g, '');
  const value = /^\d+$/.test(digits) ? Number(digits) : 0;
  return value >= 1 && Number.isSafeInteger(value) ? value : null;
}

/** The trigger described by the form, or `null` when its number is missing or wrong. */
export function triggerOf({ type, metric, counter, target }: AlertForm): AlertTrigger | null {
  const value = parseTarget(target);
  switch (type) {
    case 'newEndorsement':
      return { type };
    case 'milestone':
      return { type, metric };
    case 'dailyGain':
      return value === null ? null : { type, metric, threshold: value };
    case 'totalReached':
      return value === null ? null : { type, metric, value };
    case 'videoActivity':
    case 'videoMilestone':
      return { type, counter };
    case 'videoTotalReached':
      return value === null ? null : { type, counter, value };
  }
}

/**
 * The total of the chosen mod when it is already past the goal: such a rule would never fire.
 * `null` otherwise, and for the goal that `rule` already had.
 */
export function totalPastGoal(
  form: AlertForm,
  mods: readonly ModOverview[],
  rule: AlertRule | null,
): number | null {
  const trigger = triggerOf(form);
  if (form.scope === 'all' || trigger?.type !== 'totalReached') {
    return null;
  }
  const { metric, value } = trigger;
  const stored = rule?.trigger;
  if (
    rule?.mod?.uid === form.modUid &&
    stored?.type === 'totalReached' &&
    stored.metric === metric &&
    stored.value === value
  ) {
    return null;
  }
  const total = mods.find((mod) => mod.uid === form.modUid)?.[metric];
  return total !== undefined && total >= value ? total : null;
}

/** @param pastGoal see {@link totalPastGoal}. */
export function readAlertForm(
  form: AlertForm,
  enabled: boolean,
  pastGoal = false,
): AlertFormResult {
  const trigger = triggerOf(form);
  const missingMod = form.scope === 'one' && form.modUid === null;
  if (trigger === null || missingMod || pastGoal) {
    return {
      valid: false,
      errors: {
        ...(missingMod && { mod: 'alerts.missingMod' }),
        ...(pastGoal && { target: 'alerts.form.alreadyReached' }),
        ...(trigger === null && { target: 'alerts.invalidNumber' }),
      },
    };
  }
  return {
    valid: true,
    draft: { modUid: form.scope === 'one' ? form.modUid : null, trigger, enabled },
  };
}
