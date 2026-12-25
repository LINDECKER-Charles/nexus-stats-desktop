import type { Formatter } from '../../../core/format/formatter';
import type { Translator } from '../../../core/i18n/translator';
import type { DayRange } from '../../../core/ipc/bindings/DayRange';
import type { Granularity } from '../../../core/ipc/bindings/Granularity';
import type { ModEvent } from '../../../core/ipc/bindings/ModEvent';
import { gapKey } from '../unknown-reason';
import type { TrendLabels } from './trend-series';

/** Reads the current language: call it from a `computed`. */
export function trendLabels(formatter: Formatter, translator: Translator): TrendLabels {
  return {
    axis: ({ first }, granularity) =>
      granularity === 'month' ? monthOf(formatter, first) : formatter.shortDate(first),
    title: (range, granularity) => titleOf(formatter, translator, range, granularity),
    event: (event) => sentenceOf(translator, event),
    moreEvents: (count) => translator.plural('analytics.events.more', count),
    since: (gained, day) =>
      translator.translate('analytics.trend.since', {
        count: formatter.number(gained),
        date: formatter.longDate(day),
      }),
    read: (gained) =>
      translator.translate('analytics.trend.read', { count: formatter.number(gained) }),
    unknown: (reason) => translator.translate(gapKey(reason)),
    inProgress: translator.translate('analytics.trend.inProgress'),
    incomplete: translator.translate('analytics.trend.incomplete'),
  };
}

function monthOf(formatter: Formatter, day: string): string {
  return formatter.month(Number(day.slice(0, 4)), Number(day.slice(5, 7)));
}

function titleOf(
  formatter: Formatter,
  translator: Translator,
  { first, last }: DayRange,
  granularity: Granularity,
): string {
  if (first === last) {
    return formatter.longDate(first);
  }
  const span = translator.translate('analytics.range', {
    first: formatter.shortDate(first),
    last: formatter.longDate(last),
  });
  return granularity === 'month' ? `${monthOf(formatter, first)} (${span})` : span;
}

function sentenceOf(translator: Translator, { kind, modName, version }: ModEvent): string {
  if (kind === 'published') {
    return translator.translate('activity.published', { mod: modName });
  }
  return version === null
    ? translator.translate('analytics.events.updated', { mod: modName })
    : translator.translate('activity.updated', { mod: modName, version });
}
