/** Injected in a component opened with `Dialogs`: closes its own dialog, never another one. */
export class DialogRef {
  constructor(private readonly dismiss: (result?: unknown) => void) {}

  /** Does nothing when the user already backed out. */
  close(result?: unknown): void {
    this.dismiss(result);
  }
}
