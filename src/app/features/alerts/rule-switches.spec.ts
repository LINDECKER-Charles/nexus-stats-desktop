import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import type { Scenario } from '../../../testing/fake/scenario';
import {
  fakeApi,
  FIRST_PROFILE,
  provideFakeApi,
  SECOND_PROFILE,
} from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import type { AlertRule } from '../../core/ipc/bindings/AlertRule';
import { AlertsStore } from '../../core/state/alerts.store';
import { SessionStore } from '../../core/state/session.store';
import { Toasts } from '../../shared/toast/toasts';
import { RuleSwitches } from './rule-switches';

async function setup(scenario: Scenario = 'default') {
  const api = fakeApi({ scenario });
  TestBed.configureTestingModule({
    providers: [provideFakeApi(api), provideI18n(), RuleSwitches],
  });
  await TestBed.inject(SessionStore).load();
  const alerts = TestBed.inject(AlertsStore);
  await alerts.load();
  const rule = (id: number): AlertRule => {
    const found = alerts.data()?.find((item) => item.id === id);
    if (!found) {
      throw new Error(`No rule ${id}`);
    }
    return found;
  };
  return {
    alerts,
    rule,
    save: vi.spyOn(api, 'saveAlertRule'),
    switches: TestBed.inject(RuleSwitches),
    toasts: TestBed.inject(Toasts),
  };
}

describe('rule switches', () => {
  it('ends on the last choice, one command at a time', async () => {
    const { save, rule, switches } = await setup();
    const answer = deferred<AlertRule>();
    save.mockReturnValueOnce(answer.promise);

    const saved = switches.set(1, false);
    void switches.set(1, true);
    void switches.set(1, false);
    void switches.set(1, true);
    expect(switches.isOn(rule(1))).toBe(true);
    expect(save).toHaveBeenCalledOnce();

    answer.resolve({ ...rule(1), enabled: false });
    await saved;
    expect(save.mock.calls.map(([, , draft]) => draft.enabled)).toEqual([false, true]);
    expect(rule(1).enabled).toBe(true);
    expect(switches.isOn(rule(1))).toBe(true);
  });

  it('does not make a rule wait for another', async () => {
    const { save, rule, switches } = await setup();
    save.mockReturnValueOnce(deferred<AlertRule>().promise);
    void switches.set(1, false);
    await switches.set(2, false);
    expect(rule(2).enabled).toBe(false);
  });

  it('shows what is stored again after a failure', async () => {
    const { save, rule, switches, toasts } = await setup();
    save.mockRejectedValueOnce({ code: 'storage', message: '' });
    await switches.set(1, false);
    expect(switches.isOn(rule(1))).toBe(true);
    expect(toasts.visible()).toMatchObject([{ tone: 'danger' }]);
  });

  it('leaves the rules of the next profile alone', async () => {
    const { alerts, save, rule, switches } = await setup('two-profiles');
    const answer = deferred<AlertRule>();
    save.mockReturnValueOnce(answer.promise);
    const stored = rule(1);
    const saved = switches.set(1, false);
    void switches.set(1, true);
    await TestBed.inject(SessionStore).activateProfile(SECOND_PROFILE);
    await alerts.load();
    answer.resolve(stored);
    await saved;
    expect(save).toHaveBeenCalledOnce();
    expect(rule(1).enabled).toBe(true);
  });

  it('does not bring back a rule deleted meanwhile', async () => {
    const { alerts, save, rule, switches } = await setup();
    const answer = deferred<AlertRule>();
    save.mockReturnValueOnce(answer.promise);
    const stored = rule(1);
    const saved = switches.set(1, false);
    void switches.set(1, true);
    await alerts.remove(FIRST_PROFILE, 1);
    answer.resolve(stored);
    await saved;
    expect(save).toHaveBeenCalledOnce();
  });

  it('does not blame the next profile for a failure', async () => {
    const { save, switches, toasts } = await setup('two-profiles');
    const answer = deferred<AlertRule>();
    save.mockReturnValueOnce(answer.promise);
    const saved = switches.set(1, false);
    await TestBed.inject(SessionStore).activateProfile(SECOND_PROFILE);
    answer.reject({ code: 'storage', message: '' });
    await saved;
    expect(toasts.visible()).toEqual([]);
  });
});
