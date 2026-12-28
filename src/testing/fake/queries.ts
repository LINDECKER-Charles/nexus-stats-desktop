// Read side of the double: derives the IPC payloads from the in-memory world.

import { addDays, parseLocalDay, toLocalDay } from '../../app/core/format/local-day';
import type { ActivityFilter } from '../../app/core/ipc/bindings/ActivityFilter';
import type { ActivityItem } from '../../app/core/ipc/bindings/ActivityItem';
import type { ActivityPage } from '../../app/core/ipc/bindings/ActivityPage';
import type { AlertRule } from '../../app/core/ipc/bindings/AlertRule';
import type { AlertRuleDraft } from '../../app/core/ipc/bindings/AlertRuleDraft';
import type { DailySummary } from '../../app/core/ipc/bindings/DailySummary';
import type { Dashboard } from '../../app/core/ipc/bindings/Dashboard';
import type { DayPoint } from '../../app/core/ipc/bindings/DayPoint';
import type { DayTotals } from '../../app/core/ipc/bindings/DayTotals';
import type { ModDayStats } from '../../app/core/ipc/bindings/ModDayStats';
import type { ModDetail } from '../../app/core/ipc/bindings/ModDetail';
import type { ModOverview } from '../../app/core/ipc/bindings/ModOverview';
import { accountDays, accountGains } from './account-gains';
import { ENDORSEMENT_DAYS } from './endorsements';
import { monthsOf } from './months';
import { platformDays, videosOn } from './social/platform-days';
import { postsHistory, postsOf, postsSummary } from './social/posts';
import type { FakeMod, FakeWorld } from './world';

export const PAGE_SIZE = 20;
const HISTORY_DAYS = 90;

function daysBetween(day: string, today: string): number {
  return Math.round((parseLocalDay(today).getTime() - parseLocalDay(day).getTime()) / 86_400_000);
}

function endorsementsOn(mod: FakeMod, day: string): number {
  return mod.recentEndorsements.filter((item) => toLocalDay(new Date(item.endorsedAt)) === day)
    .length;
}

function sum(values: readonly number[]): number {
  return values.reduce((total, value) => total + value, 0);
}

function modDay(mod: FakeMod, ago: number, day: string): ModDayStats {
  const laterDownloads = sum(mod.downloadGains.slice(0, ago).map((gain) => gain ?? 0));
  const laterEndorsements = mod.recentEndorsements.filter(
    (item) => toLocalDay(new Date(item.endorsedAt)) > day,
  ).length;
  return {
    mod: mod.ref,
    downloadsGained: mod.downloadGains[ago] ?? 0,
    endorsementsGained: endorsementsOn(mod, day),
    downloadsTotal: mod.downloads - laterDownloads,
    endorsementsTotal: mod.endorsements - laterEndorsements,
  };
}

function totalsOf(mods: readonly ModDayStats[]): DayTotals {
  return {
    downloads: sum(mods.map((mod) => mod.downloadsGained)),
    endorsements: sum(mods.map((mod) => mod.endorsementsGained)),
    activeMods: mods.filter((mod) => mod.downloadsGained + mod.endorsementsGained > 0).length,
  };
}

function observed(world: FakeWorld, ago: number): boolean {
  return world.mods.some((mod) => mod.downloadGains[ago] !== null);
}

export function dailySummary(world: FakeWorld, day: string, now: Date): DailySummary {
  const today = toLocalDay(now);
  const ago = daysBetween(day, today);
  const mods = world.mods
    .map((mod) => modDay(mod, ago, day))
    .sort(
      (left, right) =>
        right.downloadsGained - left.downloadsGained ||
        right.endorsementsGained - left.endorsementsGained,
    );
  let since = ago + 1;
  while (since < world.observedDays && !observed(world, since)) {
    since++;
  }
  const previousDay = addDays(day, -1);
  const hasPrevious = ago + 1 < world.observedDays && observed(world, ago + 1);
  const ofAccount = accountGains(world, now);
  return {
    day,
    observed: observed(world, ago),
    downloadsSince: since > ago + 1 && since < world.observedDays ? addDays(today, -since) : null,
    totals: totalsOf(mods),
    previousTotals: hasPrevious
      ? totalsOf(world.mods.map((mod) => modDay(mod, ago + 1, previousDay)))
      : null,
    accountGains: ofAccount(ago),
    previousAccountGains: ofAccount(ago + 1),
    posts: postsSummary(world, day),
    platforms: platformDays(world, day),
    videos: videosOn(world, day),
    mods,
    firstDay: addDays(today, 1 - world.observedDays),
    lastDay: today,
  };
}

function history(world: FakeWorld, mods: readonly FakeMod[], days: number, now: Date): DayPoint[] {
  return Array.from({ length: days }, (_, index) => {
    const ago = days - 1 - index;
    const day = addDays(toLocalDay(now), -ago);
    const gains = mods.flatMap((mod) => mod.downloadGains[ago] ?? []);
    return {
      day,
      downloads: ago < world.observedDays && gains.length > 0 ? sum(gains) : null,
      endorsements:
        ago < ENDORSEMENT_DAYS ? sum(mods.map((mod) => endorsementsOn(mod, day))) : null,
    };
  });
}

function overview(world: FakeWorld, mod: FakeMod, now: Date): ModOverview {
  const today = toLocalDay(now);
  const weekStart = addDays(today, -6);
  return {
    ...mod.ref,
    category: mod.seed.category,
    version: mod.seed.version,
    createdAt: mod.createdAt,
    updatedAt: mod.updatedAt,
    downloads: mod.downloads,
    endorsements: mod.endorsements,
    downloadsToday: mod.downloadGains[0] ?? 0,
    endorsementsToday: endorsementsOn(mod, today),
    downloadsLast7Days: sum(mod.downloadGains.slice(0, 7).map((gain) => gain ?? 0)),
    endorsementsLast7Days: mod.recentEndorsements.filter(
      (item) => toLocalDay(new Date(item.endorsedAt)) >= weekStart,
    ).length,
    lastEndorsedAt: mod.recentEndorsements[0]?.endorsedAt ?? null,
    posts: postsOf(world, mod.ref.uid),
  };
}

export function modOverviews(world: FakeWorld, now: Date): ModOverview[] {
  return world.mods
    .map((mod) => overview(world, mod, now))
    .sort((left, right) => right.downloads - left.downloads);
}

export function modDetail(world: FakeWorld, uid: string, now: Date): ModDetail | null {
  const mod = world.mods.find((candidate) => candidate.ref.uid === uid);
  if (!mod) {
    return null;
  }
  return {
    overview: overview(world, mod, now),
    history: history(world, [mod], HISTORY_DAYS, now),
    postsHistory: postsHistory(world, uid, HISTORY_DAYS, now),
    recentEndorsements: mod.recentEndorsements.slice(0, 50),
  };
}

function matches(item: ActivityItem, filter: ActivityFilter): boolean {
  switch (filter) {
    case 'all':
      return true;
    case 'endorsements':
      return item.kind.type === 'endorsement';
    case 'alerts':
      return item.kind.type === 'alertTriggered';
    case 'videos':
      return item.kind.type === 'videoAlertTriggered';
    case 'mods':
      return item.kind.type === 'modPublished' || item.kind.type === 'modUpdated';
  }
}

function unread(world: FakeWorld): number {
  return world.activity.filter((item) => !item.read).length;
}

/** The cursor is the id of the last item returned. */
export function activityPage(
  world: FakeWorld,
  filter: ActivityFilter,
  cursor: string | null,
): ActivityPage {
  const matching = world.activity.filter(
    (item) => matches(item, filter) && (cursor === null || item.id < Number(cursor)),
  );
  const items = matching.slice(0, PAGE_SIZE);
  const last = items.at(-1);
  return {
    items,
    nextCursor: matching.length > items.length && last ? String(last.id) : null,
    unread: unread(world),
  };
}

export function dashboard(world: FakeWorld, now: Date): Dashboard {
  return {
    account: world.account,
    totals: {
      mods: world.mods.length,
      downloads: sum(world.mods.map((mod) => mod.downloads)),
      uniqueDownloads: world.account.uniqueDownloads,
      endorsements: sum(world.mods.map((mod) => mod.endorsements)),
    },
    today: dailySummary(world, toLocalDay(now), now),
    history: history(world, world.mods, 30, now),
    accountHistory: accountDays(world, 30, now),
    monthly: monthsOf(world, now).slice(-12),
    recentActivity: world.activity.slice(0, 10),
    unreadActivity: unread(world),
  };
}

/** @param id `null` to create a rule. */
export function saveRule(world: FakeWorld, id: number | null, draft: AlertRuleDraft): AlertRule {
  const rule: AlertRule = {
    id: id ?? Math.max(0, ...world.rules.map((existing) => existing.id)) + 1,
    mod: world.mods.find((mod) => mod.ref.uid === draft.modUid)?.ref ?? null,
    trigger: draft.trigger,
    enabled: draft.enabled,
  };
  world.rules =
    id === null
      ? [...world.rules, rule]
      : world.rules.map((existing) => (existing.id === id ? rule : existing));
  return rule;
}
