// 장르의 색. 무광 평면 색만 쓴다. 고리 다섯의 색은 어느 판에서나 서로, 그리고 판과 또렷이 갈린다.
const P = {
  brick:    { sky: '#4a1a24', disc: '#b04a3c', ink: '#260d12', text: '#ffeeda', beat: '#f4cf57', bass: '#2f8299', chords: '#f2a57c', melody: '#fff4e2', air: '#8cc3b4' },
  harbor:   { sky: '#0d333e', disc: '#22757a', ink: '#06181e', text: '#fdf1d8', beat: '#ff8a5b', bass: '#efbd45', chords: '#82cbab', melody: '#fff3da', air: '#e4645f' },
  moss:     { sky: '#28341f', disc: '#667a43', ink: '#141a0e', text: '#f8f1de', beat: '#ecb64a', bass: '#a94b34', chords: '#c4cf88', melody: '#fbf4e1', air: '#86b2ae' },
  signal:   { sky: '#bd6a22', disc: '#f2ba4b', ink: '#2a190c', text: '#2a190c', beat: '#c23b2d', bass: '#23788f', chords: '#fff0c9', melody: '#b8304f', air: '#2f8579' },
  midnight: { sky: '#141d38', disc: '#35498a', ink: '#090d1b', text: '#f3f0e2', beat: '#ef6d69', bass: '#5a97d8', chords: '#9aa8e0', melody: '#f8d770', air: '#76d2bd' },
  slate:    { sky: '#202326', disc: '#565e65', ink: '#101214', text: '#f1efe6', beat: '#f25d30', bass: '#d8d7cc', chords: '#95a1a9', melody: '#ffd040', air: '#5fb4ab' },
};
const OF = { house: 'brick', eurobeat: 'brick', vocaloid: 'signal', aria: 'harbor', vesper: 'midnight', trance: 'harbor', twostep: 'harbor', lofi: 'moss', ambient: 'moss', electronica: 'signal', futurebass: 'signal', chiptune: 'signal', synthwave: 'midnight', trap: 'midnight', dnb: 'midnight', techno: 'slate', dubstep: 'slate', hardcore: 'slate' };
export const LAYERS = ['beat', 'bass', 'chords', 'melody', 'air'];
const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
export const palette = (genre) => P[OF[genre] ?? 'brick'];
export const numbers = (p) => Object.fromEntries(Object.entries(p).map(([k, v]) => [k, rgb(v)]));
export const mix = (a, b, x) => a.map((v, i) => v + (b[i] - v) * x);
