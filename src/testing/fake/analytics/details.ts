// Mods, members and updates behind the figures.

import { toLocalDay } from '../../../app/core/format/local-day';
import type { AnalyticsMonth } from '../../../app/core/ipc/bindings/AnalyticsMonth';
import type { Breakdown } from '../../../app/core/ipc/bindings/Breakdown';
import type { BreakdownDimension } from '../../../app/core/ipc/bindings/BreakdownDimension';
import type { BreakdownMeasure } from '../../../app/core/ipc/bindings/BreakdownMeasure';
import type { EndorsementTiming } from '../../../app/core/ipc/bindings/EndorsementTiming';
import type { EndorserStats } from '../../../app/core/ipc/bindings/EndorserStats';
import type { LoyalMember } from '../../../app/core/ipc/bindings/LoyalMember';
import type { ModAnalytics } from '../../../app/core/ipc/bindings/ModAnalytics';
import type { ModEvent } from '../../../app/core/ipc/bindings/ModEvent';
import { monthsOf } from '../months';
import type { FakeWorld } from '../world';
import { type Coverage, givenIn } from './coverage';
import { type Span, total } from './figures';
import { agoOf, dayAt, downloadsOf, type ModHistory } from './history';

const MAX_SLICES = 8;

const rateOf = (part: number, whole: number) => (whole < 50 ? null : part / whole);

export function modRows(
  histories: readonly ModHistory[],
  coverage: Coverage,
  span: Span,
  now: Date,
): ModAnalytics[] {
  const rows = histories.filter(({ mod }) => (mod.seed.oddities?.removed ?? -1) < span.oldest);
  const all = rows.reduce((sum, { mod }) => sum + mod.downloads, 0);
  const given = givenIn(coverage, coverage.known);
  return rows.map((history) => {
    const { mod, readings } = history;
    const { removed = 0 } = mod.seed.oddities ?? {};
    const read = readings.filter(({ ago }) => ago <= span.oldest && ago >= span.newest);
    const from = Math.max(0, ...read.map((item) => (item.gain === 0 ? 0 : (item.from ?? 0))));
    const discovered = read.find((item) => item.from === null)?.ago ?? span.oldest;
    const ageDays = agoOf(toLocalDay(new Date(mod.createdAt)), now) - removed;
    return {
      mod: mod.ref,
      category: mod.seed.category,
      archived: mod.seed.oddities?.removed !== undefined,
      createdAt: mod.createdAt,
      ageDays,
      downloadsGained: total(downloadsOf([history]), span),
      downloadsSince: from > span.oldest + 1 ? dayAt(from, now) : null,
      knownFrom: discovered < span.oldest ? dayAt(discovered, now) : null,
      endorsementsGained:
        coverage.known && coverage.includes(mod.ref.uid)
          ? given.filter(({ uid }) => uid === mod.ref.uid).length
          : null,
      downloadsTotal: mod.downloads,
      endorsementsTotal: mod.endorsements,
      totalShare: mod.downloads / all,
      endorsementRate: rateOf(mod.endorsements, mod.downloads),
      downloadsPerDay: mod.downloads / Math.max(ageDays, 1),
    };
  });
}

const DIMENSIONS: Record<BreakdownDimension, (row: ModAnalytics) => string | null> = {
  mod: (row) => row.mod.name,
  game: (row) => row.mod.gameName,
  category: (row) => row.category,
};

const MEASURES: Record<BreakdownMeasure, (row: ModAnalytics) => number> = {
  downloadsGained: (row) => row.downloadsGained ?? 0,
  endorsementsGained: (row) => row.endorsementsGained ?? 0,
  downloadsTotal: (row) => row.downloadsTotal,
};

export function breakdownsOf(rows: readonly ModAnalytics[]): Breakdown[] {
  return (Object.keys(DIMENSIONS) as BreakdownDimension[]).flatMap((dimension) =>
    (Object.keys(MEASURES) as BreakdownMeasure[]).map((measure): Breakdown => {
      const groups = new Map<string | null, number>();
      for (const row of rows) {
        const label = DIMENSIONS[dimension](row);
        groups.set(label, (groups.get(label) ?? 0) + MEASURES[measure](row));
      }
      const sorted = [...groups].filter(([, value]) => value > 0).sort((a, b) => b[1] - a[1]);
      const whole = sorted.reduce((sum, [, value]) => sum + value, 0);
      const shown = sorted.length === MAX_SLICES + 1 ? sorted.length : MAX_SLICES;
      const rest = sorted.slice(shown).reduce((sum, [, value]) => sum + value, 0);
      return {
        dimension,
        measure,
        slices: sorted
          .slice(0, shown)
          .map(([label, value]) => ({ label, value, share: value / whole })),
        others:
          sorted.length > shown
            ? { count: sorted.length - shown, value: rest, share: rest / whole }
            : null,
      };
    }),
  );
}

export function timingOf(coverage: Coverage): EndorsementTiming {
  if (!coverage.known) {
    return { weekdays: null, hours: null, significant: false };
  }
  const given = givenIn(coverage, coverage.known);
  const weekdays = Array.from({ length: 7 }, () => 0);
  const hours = Array.from({ length: 24 }, () => 0);
  for (const { at } of given) {
    const weekday = (at.getDay() + 6) % 7;
    weekdays[weekday] = (weekdays[weekday] ?? 0) + 1;
    hours[at.getHours()] = (hours[at.getHours()] ?? 0) + 1;
  }
  return { weekdays, hours, significant: given.length >= 30 };
}

export function endorsersOf(coverage: Coverage): EndorserStats {
  if (!coverage.known) {
    return { members: null, loyalMembers: null, top: [] };
  }
  const members = new Map<number, { member: LoyalMember; mods: Set<string> }>();
  for (const { at, uid, member } of givenIn(coverage, coverage.known)) {
    const lastEndorsedAt = at.toISOString();
    const known = members.get(member.memberId);
    const mods = (known?.mods ?? new Set()).add(uid);
    const latest = known && known.member.lastEndorsedAt > lastEndorsedAt;
    members.set(member.memberId, {
      mods,
      member: {
        memberId: member.memberId,
        memberName: member.memberName,
        memberAvatarUrl: member.memberAvatarUrl,
        memberProfileUrl: member.memberProfileUrl,
        mods: mods.size,
        lastEndorsedAt: latest ? known.member.lastEndorsedAt : lastEndorsedAt,
      },
    });
  }
  const loyal = [...members.values()].map(({ member }) => member).filter(({ mods }) => mods > 1);
  return {
    members: members.size,
    loyalMembers: loyal.length,
    top: loyal
      .sort((a, b) => b.mods - a.mods || b.lastEndorsedAt.localeCompare(a.lastEndorsedAt))
      .slice(0, 10),
  };
}

/** Updates of a mod, those of its oddities or an invented one, and those of the activity. */
function updatesOf(world: FakeWorld, { mod }: ModHistory, index: number, now: Date) {
  const { updated, removed = -1 } = mod.seed.oddities ?? {};
  const recorded = world.activity.flatMap((item) =>
    'mod' in item && item.mod.uid === mod.ref.uid && item.kind.type === 'modUpdated'
      ? { day: toLocalDay(new Date(item.occurredAt)), version: item.kind.version }
      : [],
  );
  const from = updated?.from ?? 28 + index * 13;
  const count = updated?.every ? Math.floor((mod.seed.age - from) / updated.every) : 1;
  const older = Array.from({ length: count }, (_, position) => ({
    day: dayAt(from + position * (updated?.every ?? 0), now),
    version: `1.${count - position}.0`,
    ago: from + position * (updated?.every ?? 0),
  })).filter(({ ago }) => ago < mod.seed.age && ago > removed);
  return [...recorded, ...older.map(({ day, version }) => ({ day, version }))];
}

export function eventsOf(
  world: FakeWorld,
  histories: readonly ModHistory[],
  now: Date,
): ModEvent[] {
  const events = histories.flatMap((history, index): ModEvent[] => {
    const { mod } = history;
    const event = { modUid: mod.ref.uid, modName: mod.ref.name };
    return [
      { ...event, day: toLocalDay(new Date(mod.createdAt)), kind: 'published', version: null },
      ...updatesOf(world, history, index, now).map((update) => ({
        ...event,
        ...update,
        kind: 'updated' as const,
      })),
    ];
  });
  return events.sort((left, right) => left.day.localeCompare(right.day));
}

export function analyticsMonths(world: FakeWorld, now: Date): AnalyticsMonth[] {
  // Older months are still being read.
  const known = world.scenario === 'edge-cases' ? 14 : Infinity;
  return monthsOf(world, now)
    .slice(-known)
    .map((point) => ({
      ...point,
      uniqueShare: rateOf(point.uniqueDownloads, point.downloads),
      inProgress: point.year === now.getFullYear() && point.month === now.getMonth() + 1,
    }));
}
