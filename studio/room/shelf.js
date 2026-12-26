// 선반: 지금 곡과 바로 앞 곡의 악보 글을 들고 있고, 이 브라우저에도 남긴다.
// 새 곡이 오면 엔진은 앞 글을 바로 버리므로, 고칠 때마다 여기 옮겨 적어 둔다.
const KEY = 'jangdan.studio.1';
const good = (x) => typeof x?.src === 'string' && x.src.trim().length > 0;

export class Shelf {
  now = null; prev = null; kept = true; #next = null;
  constructor(engine) { this.e = engine; }
  /** 지난번에 남긴 것. 없거나 깨졌으면 null. */
  read() { try { const x = JSON.parse(localStorage.getItem(KEY)); return good(x?.now) ? { now: x.now, prev: good(x.prev) ? x.prev : null } : null; } catch { return null; } }
  /** 곧 올 곡이 무엇인지 적어 둔다. null이면 같은 곡을 고친 것이라 앞 곡을 밀어내지 않는다. */
  expect(next) { this.#next = next; }
  /** 엔진에 곡이 걸렸을 때. */
  arrive() {
    const n = this.#next; this.#next = null; const ask = n ? n.ask ?? null : this.now?.ask ?? null;
    if (n && 'prev' in n) this.prev = n.prev; else if (n && this.now) this.prev = this.now;
    this.now = { src: this.e.src, title: this.e.song.title, ask }; if (!n?.quiet) this.#write();
  }
  /** 음을 고쳤을 때. */
  note() { if (!this.now) return; this.now.src = this.e.src; this.#write(); }
  #write() { try { localStorage.setItem(KEY, JSON.stringify({ now: this.now, prev: this.prev })); this.kept = true; } catch { this.kept = false; } }
}
