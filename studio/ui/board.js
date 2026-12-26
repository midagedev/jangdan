// 노트북 자판. 글자(key)가 아니라 자리(code)로 읽는다. 한글 입력 상태에서도 같은 자리가 같은 소리를 낸다.
const writes = (n) => n?.isContentEditable || (/^(INPUT|TEXTAREA|SELECT)$/.test(n?.tagName ?? '') && !['checkbox', 'radio', 'button'].includes(n.type));

export class Board {
  /** layers: 자리와 사건을 받아, 제 것이면 뗄 때 부를 함수나 true를 돌려주는 것들. 앞의 것이 먼저 본다. */
  layers = []; held = new Map(); used = false; onUse = null;
  constructor() {
    addEventListener('keydown', (e) => this.#down(e)); addEventListener('keyup', (e) => this.lift(e.code)); addEventListener('blur', () => this.all()); document.addEventListener('visibilitychange', () => { if (document.hidden) this.all(); });
    document.addEventListener('focusin', (e) => { if (writes(e.target)) this.all(); }); navigator.keyboard?.getLayoutMap?.().then((m) => { this.map = m; this.onUse?.(this.used); }).catch(() => {});
  }
  on(code) { return this.held.has(code); }
  /** 그 자리에 적힌 글자. */
  letter(code) { const x = this.map?.get(code); if (x && /^[\x21-\x7e]$/.test(x)) return x.toUpperCase(); return { Semicolon: ';', Quote: '\'', Comma: ',', Period: '.', Slash: '/' }[code] ?? code.replace(/^(Key|Digit)/, ''); }
  #down(e) {
    if (e.key === 'Meta' || e.key === 'Control' || e.key === 'Alt') { this.all(); return; } if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (writes(e.target) && e.code !== 'Escape') return; if (e.repeat || this.held.has(e.code)) { if (this.held.has(e.code)) e.preventDefault(); return; }
    for (const f of this.layers) { const up = f(e.code, e); if (up) { e.preventDefault(); this.held.set(e.code, typeof up === 'function' ? up : null); return; } }
  }
  lift(code) { if (!this.held.has(code)) return; const up = this.held.get(code); this.held.delete(code); up?.(); }
  /** 누른 것을 모두 뗀다. 창을 떠나거나 글을 쓰러 가면 음이 붙어 남지 않게. */
  all() { for (const c of [...this.held.keys()]) this.lift(c); }
  /** 자판을 쓰기 시작하면 글자를 보이고, 마우스만 쓰면 숨긴다. */
  use(on) { if (this.used === on) return; this.used = on; this.onUse?.(on); }
}
