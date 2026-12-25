/** Tiny typed event emitter (no dependency). */
export class Emitter<Events extends object> {
  private handlers: { [K in keyof Events]?: Set<(payload: Events[K]) => void> } = {};

  on<K extends keyof Events>(event: K, handler: (payload: Events[K]) => void): () => void {
    const set = (this.handlers[event] ??= new Set());
    set.add(handler);
    return () => set.delete(handler);
  }

  emit<K extends keyof Events>(event: K, payload: Events[K]): void {
    this.handlers[event]?.forEach((h) => {
      try {
        h(payload);
      } catch (err) {
        console.error(`[emitter] handler error on ${String(event)}`, err);
      }
    });
  }
}
