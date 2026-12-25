import type { Provider } from '@angular/core';

export interface Environment {
  readonly production: boolean;
  readonly apiProvider: Provider;
}
