import type { ComponentFixture } from '@angular/core/testing';

/** Sends the form twice in a row, as an impatient double press does. */
export async function submitTwice(root: HTMLElement, fixture: ComponentFixture<unknown>) {
  for (let press = 0; press < 2; press++) {
    root.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
    await fixture.whenStable();
  }
}

/** The first button whose name starts with `name`. */
export function buttonOf(root: ParentNode, name: string): HTMLButtonElement {
  const button = [...root.querySelectorAll('button')].find((item) =>
    (item.getAttribute('aria-label') ?? item.textContent.trim()).startsWith(name),
  );
  if (!button) {
    throw new Error(`No button "${name}"`);
  }
  return button;
}

export function fill(input: HTMLInputElement | undefined, text: string): void {
  if (!input) {
    throw new Error('No such field');
  }
  input.value = text;
  input.dispatchEvent(new Event('input'));
}
