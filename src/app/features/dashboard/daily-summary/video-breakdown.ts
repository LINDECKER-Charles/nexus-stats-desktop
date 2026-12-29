import type { DailyVideo } from '../../../core/ipc/bindings/DailyVideo';
import type { ModRef } from '../../../core/ipc/bindings/ModRef';
import type { Platform } from '../../../core/ipc/bindings/Platform';
import type { VideoCounter } from '../../../core/ipc/bindings/VideoCounter';
import type { VideoRef } from '../../../core/ipc/bindings/VideoRef';

interface Metric {
  gain: number | null;
  total: number | null;
  partial: boolean;
  totalPartial: boolean;
}
export type Metrics = Record<VideoCounter, Metric>;
export interface Clip {
  video: VideoRef;
  metrics: Metrics;
}
export interface PlatformGroup {
  platform: Platform;
  clips: Clip[];
  metrics: Metrics;
}
export interface VideoGroup {
  key: string;
  mod: ModRef | null;
  platforms: PlatformGroup[];
}

const counters: VideoCounter[] = ['views', 'likes', 'comments'];
const metricsOf = (get: (key: VideoCounter) => Metric): Metrics => ({
  views: get('views'),
  likes: get('likes'),
  comments: get('comments'),
});

// Missing figures contribute neither a zero nor a false impression of completeness.
function sum(clips: Clip[], key: VideoCounter): Metric {
  const result: Metric = { gain: null, total: null, partial: false, totalPartial: false };
  for (const clip of clips) {
    const m = clip.metrics[key];
    if (m.gain !== null) result.gain = (result.gain ?? 0) + m.gain;
    if (m.total !== null) result.total = (result.total ?? 0) + m.total;
    result.partial ||= m.partial || m.gain === null;
    result.totalPartial ||= m.totalPartial || m.total === null;
  }
  return result;
}

function compareMetrics(a: Metrics, b: Metrics): number {
  for (const key of counters) {
    const left = a[key].gain,
      right = b[key].gain;
    if (left !== right) return left === null ? 1 : right === null ? -1 : right - left;
  }
  return 0;
}

function byPlatform(rows: Clip[]): PlatformGroup[] {
  const platforms = new Map<Platform, Clip[]>();
  for (const clip of rows) {
    const key = clip.video.platform;
    const clips = platforms.get(key) ?? [];
    clips.push(clip);
    platforms.set(key, clips);
  }
  return Array.from(platforms, ([platform, clips]) => ({
    platform,
    clips: clips.sort(
      (a, b) => compareMetrics(a.metrics, b.metrics) || a.video.title.localeCompare(b.video.title),
    ),
    metrics: metricsOf((key) => sum(clips, key)),
  })).sort((a, b) => a.platform.localeCompare(b.platform));
}

// Compare the most active platform for each mod. Never mix views from different sources.
function best(group: VideoGroup): Metrics {
  return group.platforms
    .map((p) => p.metrics)
    .reduce((a, b) => (compareMetrics(a, b) <= 0 ? a : b));
}

export function videoBreakdown(
  videos: readonly DailyVideo[],
  day: string,
  days: number,
  filter: Platform | null = null,
) {
  const all = new Map<number, Clip>();
  const groups = new Map<string, { mod: ModRef | null; clips: Clip[] }>();
  let observed = false;
  for (const row of videos) {
    const period = row.periods.find((p) => p.days === days);
    if (!period || (row.publishedOn > day && counters.every((key) => period.gained[key] === null)))
      continue;
    if (all.has(row.video.id)) continue;
    const metrics = metricsOf((key) => ({
      gain: period.gained[key],
      partial: period.partial[key],
      total: row.readOn && row.readOn <= day ? row.totals[key] : null,
      totalPartial: row.readOn !== day,
    }));
    const clip = { video: row.video, metrics };
    all.set(row.video.id, clip);
    observed ||= period.observed;
    if (filter && row.video.platform !== filter) continue;
    const mods = new Map(row.mods.map((mod) => [mod.uid, mod]));
    for (const mod of mods.size ? mods.values() : [null]) {
      const key = mod ? 'mod:' + mod.uid : 'unlinked';
      const group = groups.get(key) ?? { mod, clips: [] as Clip[] };
      group.clips.push(clip);
      groups.set(key, group);
    }
  }
  const active: VideoGroup[] = [],
    quiet: VideoGroup[] = [],
    unknown: VideoGroup[] = [];
  for (const [key, { mod, clips }] of groups) {
    const group = { key, mod, platforms: byPlatform(clips) };
    // A gain and a correction can cancel out while two publications were active.
    if (clips.some((c) => counters.some((k) => (c.metrics[k].gain ?? 0) !== 0))) active.push(group);
    else if (
      clips.some((c) => counters.some((k) => c.metrics[k].gain === null || c.metrics[k].partial))
    )
      unknown.push(group);
    else quiet.push(group);
  }
  const byName = (a: VideoGroup, b: VideoGroup) =>
    (a.mod?.name ?? '').localeCompare(b.mod?.name ?? '');
  active.sort((a, b) => compareMetrics(best(a), best(b)) || byName(a, b));
  const platforms = byPlatform([...all.values()]);
  return { platforms, active, quiet: quiet.sort(byName), unknown: unknown.sort(byName), observed };
}
