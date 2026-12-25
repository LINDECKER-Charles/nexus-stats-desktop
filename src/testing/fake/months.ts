import type { MonthPoint } from '../../app/core/ipc/bindings/MonthPoint';
import { ACCOUNT_SEED } from './catalog';
import type { FakeWorld } from './world';

/** Every month since the first download, oldest first, from the gains of each day. */
export function monthsOf(world: FakeWorld, now: Date): MonthPoint[] {
  const months = new Map<string, { year: number; month: number; downloads: number }>();
  const mods = [...world.mods, ...world.removedMods];
  const oldest = Math.max(-1, ...mods.map((mod) => mod.seed.age));
  for (let ago = oldest; ago >= 0; ago--) {
    const date = new Date(now.getFullYear(), now.getMonth(), now.getDate() - ago);
    const [year, month] = [date.getFullYear(), date.getMonth() + 1];
    const key = `${year}-${month}`;
    const gained = mods.reduce((total, mod) => total + (mod.dailyGains[ago] ?? 0), 0);
    const downloads = (months.get(key)?.downloads ?? 0) + gained;
    months.set(key, { year, month, downloads });
  }
  return [...months.values()].map((month) => ({
    ...month,
    uniqueDownloads: Math.floor(month.downloads * ACCOUNT_SEED.uniqueShare),
  }));
}
