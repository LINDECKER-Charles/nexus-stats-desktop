import { Component } from '@angular/core';
import { TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import { Toasts } from '../toast/toasts';
import { ExternalLink } from './external-link';

const URL = 'https://www.nexusmods.com/profile/LanternSmith';

@Component({
  imports: [ExternalLink],
  template: `<a [appExternalLink]="url">Profile</a>`,
})
class Host {
  protected readonly url = URL;
}

async function render() {
  const api = fakeApi();
  const openExternal = vi.spyOn(api, 'openExternal').mockResolvedValue();
  TestBed.configureTestingModule({ providers: [provideFakeApi(api), provideI18n()] });
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(Host);
  await fixture.whenStable();
  const link = (fixture.nativeElement as HTMLElement).querySelector('a');
  const press = (type: string, button: number) => {
    const event = new MouseEvent(type, { button, bubbles: true, cancelable: true });
    link?.dispatchEvent(event);
    return event;
  };
  return { openExternal, link, press };
}

describe('external link', () => {
  it.each([
    ['click', 0],
    ['auxclick', 1],
  ])('opens the system browser on %s', async (type, button) => {
    const { openExternal, link, press } = await render();
    expect(link?.getAttribute('href')).toBe(URL);
    expect(press(type, button).defaultPrevented).toBe(true);
    expect(openExternal).toHaveBeenCalledExactlyOnceWith(URL);
  });

  it('leaves the right button to the context menu', async () => {
    const { openExternal, press } = await render();
    expect(press('auxclick', 2).defaultPrevented).toBe(false);
    expect(openExternal).not.toHaveBeenCalled();
  });

  it('says when the browser cannot be opened', async () => {
    const { openExternal, press } = await render();
    openExternal.mockRejectedValue({ code: 'internal', message: '' });
    press('click', 0);
    await vi.waitFor(() =>
      expect(TestBed.inject(Toasts).visible()).toMatchObject([{ tone: 'danger' }]),
    );
  });
});
