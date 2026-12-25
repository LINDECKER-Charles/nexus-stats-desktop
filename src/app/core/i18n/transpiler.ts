import { Injectable } from '@angular/core';
import type { TranslocoTranspiler, TranspileParams } from '@jsverse/transloco';

const PLACEHOLDER = /{{\s*(\w+)\s*}}/g;

/**
 * Fills the placeholders in one pass. The default transpiler reads the values it has just inserted
 * again: a mod named `{{mod}}` would make it loop for ever.
 */
@Injectable()
export class SinglePassTranspiler implements TranslocoTranspiler {
  transpile({ value, params = {} }: TranspileParams): unknown {
    return typeof value === 'string'
      ? value.replace(PLACEHOLDER, (_, name: string) => String(params[name] ?? ''))
      : value;
  }
}
