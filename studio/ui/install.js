// 내 컴퓨터에 두고 에이전트와 함께 쓰는 길. 바뀔 글은 모두 여기 있다.
import { el, icon, ICON } from './hud.js';
/** 설치 명령. 비어 있으면 화면에 "coming soon"이라고 적힌다. 되는 명령이 정해지면 여기만 채운다. */
export const INSTALL = '';
export const SOURCE = 'https://github.com/midagedev/jangdan';
/** 에이전트에게 붙여 넣을 한 줄. */
export const ASK = `Read ${SOURCE} and help me set up Jangdan on this computer. Then let's write a song together.`;

export class Install {
  constructor() {
    this.link = el('button', { type: 'button', id: 'install', 'aria-haspopup': 'dialog', onclick: (e) => { this.open(); this.byHand = e.detail > 0; } }, 'Install locally & make music with your agent');
    const copy = (text) => { const b = el('button', { type: 'button', class: 'copy', onclick: async () => { try { await navigator.clipboard.writeText(text); b.textContent = 'Copied'; } catch { const r = document.createRange(); r.selectNodeContents(b.previousSibling); getSelection().removeAllRanges(); getSelection().addRange(r); b.textContent = 'Press copy'; } setTimeout(() => { b.textContent = 'Copy'; }, 1800); } }, 'Copy'); return b; };
    const slot = (text) => el('div', { class: 'slot' }, el('code', {}, text), copy(text)); this.shut = el('button', { type: 'button', class: 'shut', 'aria-label': 'Close', onclick: () => this.close() }, icon(ICON.close));
    this.root = el('dialog', { id: 'paper', 'aria-labelledby': 'paper-t' }, this.shut, el('h2', { id: 'paper-t' }, 'Take the studio home'),
      el('p', {}, 'A song here is one plain text file. In the local version, you turn the knobs while Claude Code, Codex or any other agent edits the same song.'),
      el('h3', {}, '1. Install'), INSTALL ? slot(INSTALL) : el('p', { class: 'soon' }, 'Coming soon'), el('h3', {}, '2. Tell your agent'), slot(ASK), ...(INSTALL ? [] : [el('p', { class: 'fine' }, 'The local version isn\'t out yet, so for now your agent can only read the project.')]),
      el('p', { class: 'out' }, el('a', { href: SOURCE, target: '_blank', rel: 'noopener' }, 'See it on GitHub')));
    this.root.addEventListener('close', () => { if (this.byHand) this.link.blur(); }); this.root.addEventListener('click', (e) => { if (e.target === this.root) this.close(); }); this.root.addEventListener('keydown', (e) => e.stopPropagation()); document.body.append(this.link, this.root); this.link.hidden = true;
  }
  open() { this.root.showModal(); } close() { this.root.close(); }
}
