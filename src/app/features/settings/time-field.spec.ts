import { Component, signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';

import { TimeField } from './time-field';

const saved = vi.fn<(time: string) => void>();

@Component({
  imports: [TimeField],
  template: `
    @if (shown()) {
      <app-time-field value="20:00" label="Time" (changed)="save($event)" />
    }
  `,
})
class Host {
  readonly shown = signal(true);
  protected readonly save = saved;
}

async function render() {
  const fixture = TestBed.createComponent(Host);
  await fixture.whenStable();
  const type = (time: string) => {
    const field = (fixture.nativeElement as HTMLElement).querySelector('input');
    if (field) {
      field.value = time;
      field.dispatchEvent(new Event('change'));
    }
  };
  const leave = async () => {
    fixture.componentInstance.shown.set(false);
    await fixture.whenStable();
  };
  return { type, leave };
}

describe('time field', () => {
  beforeEach(() => {
    saved.mockClear();
  });

  it('keeps what was typed just before leaving the page', async () => {
    const { type, leave } = await render();
    type('07:30');
    expect(saved).not.toHaveBeenCalled();
    await leave();
    expect(saved).toHaveBeenCalledExactlyOnceWith('07:30');
  });

  it.each(['', '20:00'])('has nothing to save for %j', async (time) => {
    const { type, leave } = await render();
    type(time);
    await leave();
    expect(saved).not.toHaveBeenCalled();
  });
});
