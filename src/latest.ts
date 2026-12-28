/** Sends one command per device at a time, and skips all but the newest of those that wait. */
export class Latest<T> {
  private pending = new Map<string, T>();

  get size() {
    return this.pending.size;
  }

  get(id: string) {
    return this.pending.get(id);
  }

  /** Returns true to the caller that saw the newest command through. */
  async run(id: string, command: T, send: (command: T) => Promise<void>) {
    const running = this.pending.has(id);
    this.pending.set(id, command);
    if (running) return false;
    try {
      for (;;) {
        const next = this.pending.get(id)!;
        await send(next);
        if (this.pending.get(id) === next) return true;
      }
    } finally {
      this.pending.delete(id);
    }
  }
}
