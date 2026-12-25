// What a synchronisation of the double discovers: a few downloads and one new endorsement.

import type { SyncReport } from '../../app/core/ipc/bindings/SyncReport';
import { endorsersOf, newEndorser } from './members';
import { between, pick } from './random';
import { endorsementActivity, type FakeWorld } from './world';

export function simulateSync(world: FakeWorld, random: () => number, now: Date): SyncReport {
  let downloadsGained = 0;
  for (const mod of world.mods) {
    const gain = between(random, 0, Math.ceil(mod.seed.pace / 20));
    mod.downloads += gain;
    mod.downloadGains[0] = (mod.downloadGains[0] ?? 0) + gain;
    mod.dailyGains[0] = (mod.dailyGains[0] ?? 0) + gain;
    downloadsGained += gain;
  }
  if (world.mods.length === 0) {
    return { downloadsGained: 0, newEndorsements: 0, newMods: 0, alertsTriggered: 0 };
  }
  const mod = pick(random, world.mods);
  const endorsement = {
    ...newEndorser(random, endorsersOf([...mod.recentEndorsements, ...mod.olderEndorsements])),
    endorsedAt: now.toISOString(),
  };
  mod.endorsements++;
  mod.recentEndorsements.unshift(endorsement);
  world.activity.unshift({
    id: (world.activity[0]?.id ?? 0) + 1,
    occurredAt: endorsement.endorsedAt,
    read: false,
    mod: mod.ref,
    kind: endorsementActivity(endorsement),
  });
  return { downloadsGained, newEndorsements: 1, newMods: 0, alertsTriggered: 0 };
}
