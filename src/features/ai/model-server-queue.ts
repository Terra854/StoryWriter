/** In-memory FIFO for reviewed work in one editor session. Never stores inputs or previews. */

/** A waiter can be withdrawn while the previous owner is still running. */
export interface ServerSlot {
  waiting: Promise<'ready' | 'expired' | 'cancelled'> | null;
  release: () => void;
}

/** Profiles and API prefixes can point to one server. Match common loopback spellings too. */
function serverKey(destination: string) {
  try {
    const url = new window.URL(destination);
    const host = url.hostname.toLowerCase().replace(/\.$/, '');
    const loopback = host === 'localhost' || host === '[::1]' || /^127(?:\.\d{1,3}){3}$/.test(host);
    return JSON.stringify([
      loopback ? 'loopback' : host,
      url.port || (url.protocol === 'https:' ? '443' : '80'),
    ]);
  } catch {
    // An older bridge may omit a destination. Fail conservatively into one shared lane.
    // The native approval still validates the endpoint before allowing provider access.
    return 'unknown';
  }
}

/** Only the current owner may wake its successor. Every completion path releases its own slot. */
export class ModelServerQueue {
  private readonly lanes = new Map<string, Array<() => void>>();

  /** Expiry is absolute, so a stalled first request cannot keep an unapproved retry alive. */
  reserve(destination: string, expiresAt: number): ServerSlot {
    const key = serverKey(destination);
    const lane = this.lanes.get(key) ?? [];
    this.lanes.set(key, lane);
    let settle: ((outcome: 'ready' | 'expired' | 'cancelled') => void) | undefined;
    let timer: number | undefined;
    const waiting = lane.length
      ? new Promise<'ready' | 'expired' | 'cancelled'>((resolve) => {
          settle = resolve;
        })
      : null;
    const grant = () => {
      window.clearTimeout(timer);
      settle?.('ready');
    };
    const release = () => {
      const index = lane.indexOf(grant);
      if (index < 0) return;
      window.clearTimeout(timer);
      lane.splice(index, 1);
      settle?.('cancelled');
      if (!lane.length) this.lanes.delete(key);
      else if (index === 0) lane[0]();
    };
    lane.push(grant);
    if (waiting) {
      timer = window.setTimeout(
        () => {
          settle?.('expired');
          release();
        },
        Math.max(0, expiresAt - window.performance.now()),
      );
    }
    return { waiting, release };
  }
}
