import type en from './en.json';

type Leaves<T> = {
  [K in keyof T & string]: T[K] extends string ? K : `${K}.${Leaves<T[K]>}`;
}[keyof T & string];

type Plurals<T> = {
  [K in keyof T & string]: T[K] extends string
    ? never
    : T[K] extends { one: string; other: string }
      ? K
      : `${K}.${Plurals<T[K]>}`;
}[keyof T & string];

export type TranslationKey = Leaves<typeof en>;
/** Keys holding a `one` and an `other` form. */
export type PluralKey = Plurals<typeof en>;
