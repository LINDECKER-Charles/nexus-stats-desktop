import type { AlertRule } from '../../core/ipc/bindings/AlertRule';
import type { AlertTrigger } from '../../core/ipc/bindings/AlertTrigger';
import type { ModOverview } from '../../core/ipc/bindings/ModOverview';
import {
  type AlertForm,
  alertFormOf,
  newAlertForm,
  parseTarget,
  readAlertForm,
  totalPastGoal,
  triggerOf,
} from './alert-form';

const MOD = {
  uid: '42',
  name: 'Lanterns',
  gameName: 'Game',
  url: '',
  thumbnailUrl: null,
  adultContent: false,
};

describe('alert target', () => {
  it.each([
    ['1', 1],
    [' 50 ', 50],
    ['1 000', 1000],
    ['1\u202f000\u00a0000', 1_000_000],
    ['007', 7],
  ])('reads %j', (text, expected) => {
    expect(parseTarget(text)).toBe(expected);
  });

  it.each(['', ' ', '0', '-5', '1.5', '1,5', '1e3', 'ten', '99999999999999999999'])(
    'refuses %j',
    (text) => {
      expect(parseTarget(text)).toBeNull();
    },
  );
});

describe('alert form', () => {
  const triggers: AlertTrigger[] = [
    { type: 'newEndorsement' },
    { type: 'dailyGain', metric: 'endorsements', threshold: 5 },
    { type: 'totalReached', metric: 'downloads', value: 10_000 },
    { type: 'milestone', metric: 'endorsements' },
    { type: 'videoActivity', counter: 'likes' },
    { type: 'videoTotalReached', counter: 'views', value: 5_000 },
    { type: 'videoMilestone', counter: 'comments' },
  ];

  it.each(triggers)('gives back the rule it was filled from: $type', (trigger) => {
    for (const mod of [null, MOD]) {
      const rule: AlertRule = { id: 1, mod, trigger, enabled: false };
      expect(readAlertForm(alertFormOf(rule), rule.enabled)).toEqual({
        valid: true,
        draft: { modUid: mod?.uid ?? null, trigger, enabled: false },
      });
    }
  });

  it('starts valid, for every mod or for the one asked', () => {
    expect(readAlertForm(newAlertForm(), true)).toMatchObject({ draft: { modUid: null } });
    expect(readAlertForm(newAlertForm('42'), true)).toMatchObject({ draft: { modUid: '42' } });
  });

  it('reports every mistake at once', () => {
    const form = { ...newAlertForm(), scope: 'one', target: '0' } as const;
    expect(readAlertForm(form, true)).toEqual({
      valid: false,
      errors: { mod: 'alerts.missingMod', target: 'alerts.invalidNumber' },
    });
  });

  it('ignores answers that the choices made irrelevant', () => {
    const form = { ...newAlertForm('42'), scope: 'all', type: 'milestone', target: 'x' } as const;
    expect(readAlertForm(form, true)).toEqual({
      valid: true,
      draft: { modUid: null, trigger: { type: 'milestone', metric: 'downloads' }, enabled: true },
    });
    expect(triggerOf({ ...form, type: 'dailyGain' })).toBeNull();
  });
});

describe('total past the goal', () => {
  const mods = [{ ...MOD, downloads: 1_200, endorsements: 40 } as ModOverview];
  const goal = (target: string, changes: Partial<AlertForm> = {}): AlertForm => ({
    ...newAlertForm('42'),
    type: 'totalReached',
    target,
    ...changes,
  });
  const stored: AlertRule = {
    id: 1,
    mod: MOD,
    trigger: { type: 'totalReached', metric: 'downloads', value: 1_000 },
    enabled: true,
  };

  it.each([
    ['1000', 1_200],
    ['1200', 1_200],
    ['1201', null],
    ['', null],
  ])('compares %j with the total of the mod', (target, expected) => {
    expect(totalPastGoal(goal(target), mods, null)).toBe(expected);
  });

  it('only concerns the total of one known mod', () => {
    expect(totalPastGoal(goal('10', { scope: 'all' }), mods, null)).toBeNull();
    expect(totalPastGoal(goal('10', { type: 'dailyGain' }), mods, null)).toBeNull();
    expect(totalPastGoal(goal('10', { modUid: '7' }), mods, null)).toBeNull();
    expect(totalPastGoal(goal('50', { metric: 'endorsements' }), mods, null)).toBeNull();
  });

  it('accepts the goal a rule already had, not a new one', () => {
    expect(totalPastGoal(goal('1000'), mods, stored)).toBeNull();
    expect(totalPastGoal(goal('900'), mods, stored)).toBe(1_200);
    expect(totalPastGoal(goal('1000'), mods, { ...stored, mod: null })).toBe(1_200);
  });

  it('is a mistake of the target', () => {
    expect(readAlertForm(goal('1000'), true, true)).toEqual({
      valid: false,
      errors: { target: 'alerts.form.alreadyReached' },
    });
  });
});
