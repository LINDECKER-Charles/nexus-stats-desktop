import { TestBed } from '@angular/core/testing';

import type { ModRef } from '../../core/ipc/bindings/ModRef';
import { AdultContent } from './adult-content';

const mod = (uid: string, adultContent: boolean): ModRef => ({
  uid,
  name: uid,
  gameName: '',
  url: '',
  thumbnailUrl: null,
  adultContent,
});

describe('AdultContent', () => {
  it('hides adult mods until they are revealed one by one', () => {
    const adultContent = TestBed.inject(AdultContent);
    expect(adultContent.isHidden(mod('a', false))).toBe(false);
    expect(adultContent.isHidden(mod('b', true))).toBe(true);

    adultContent.reveal(mod('b', true));
    expect(adultContent.isHidden(mod('b', true))).toBe(false);
    expect(adultContent.isHidden(mod('c', true))).toBe(true);
  });
});
