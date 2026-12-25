import type { TranslationKey } from '../../core/i18n/translation-key';
import type { UnknownReason } from '../../core/ipc/bindings/UnknownReason';

const GAPS = {
  firstReading: 'analytics.gaps.firstReading',
  notCovered: 'analytics.gaps.notCovered',
  notPublished: 'analytics.gaps.notPublished',
  withdrawn: 'analytics.gaps.withdrawn',
  tooFew: 'analytics.gaps.tooFew',
} as const satisfies Partial<Record<UnknownReason, TranslationKey>>;

/** In a few words, for a day of a chart or the cell of a table. */
export function gapKey(reason: UnknownReason): TranslationKey {
  return reason in GAPS ? GAPS[reason as keyof typeof GAPS] : 'common.notObserved';
}
