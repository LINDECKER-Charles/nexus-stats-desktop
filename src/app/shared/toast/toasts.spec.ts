import { TestBed } from '@angular/core/testing';

import {
  fakeApi,
  FIRST_PROFILE,
  provideFakeApi,
  SECOND_PROFILE,
} from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { ActiveProfile } from '../../core/state/active-profile';
import { Toasts } from './toasts';

function setup() {
  TestBed.configureTestingModule({ providers: [provideFakeApi(fakeApi()), provideI18n()] });
  const profile = TestBed.inject(ActiveProfile);
  profile.set(FIRST_PROFILE);
  const toasts = TestBed.inject(Toasts);
  return { profile, toasts, messages: () => toasts.visible().map(({ message }) => message) };
}

describe('toasts', () => {
  it('go away with the profile they were about', () => {
    const { messages, profile, toasts } = setup();
    toasts.success('5 new downloads');
    profile.set(SECOND_PROFILE);
    expect(messages()).toEqual([]);
    toasts.success('LanternSmith is no longer followed');
    expect(messages()).toEqual(['LanternSmith is no longer followed']);
  });

  it('say nothing of an action once another profile is shown', () => {
    const { messages, profile, toasts } = setup();
    const ofFirst = toasts.ofProfile();
    ofFirst.success('before');
    expect(messages()).toEqual(['before']);
    profile.set(SECOND_PROFILE);
    ofFirst.success('after');
    ofFirst.showError({ code: 'storage', message: '' });
    expect(messages()).toEqual([]);
  });
});
