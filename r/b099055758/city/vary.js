// 곡의 씨앗 → 도시. 같은 곡이면 늘 같은 도시가 선다(보낸 주소로 열어도 같다).
// 드문 도시는 눈 오는 도시와 정전된 도시의 은하수, 합쳐서 스무 번에 한 번(RARE). 씨앗으로만 정하고, 확률을 따로 만지지 않는다.
export const RARE = 0.05;
export function dice(text) { let h = 2166136261; for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619); return () => { h = (h + 0x6d2b79f5) | 0; let t = Math.imul(h ^ (h >>> 15), 1 | h); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
/** 장르마다 잦은 하늘. [날씨, 몫] */
const SKY = {
  house: [['rain', 5], ['drizzle', 2], ['clear', 3]], lofi: [['rain', 8], ['mist', 2]], synthwave: [['clear', 7], ['mist', 3]], futurebass: [['clear', 6], ['drizzle', 4]], dubstep: [['rain', 5], ['mist', 5]], trance: [['aurora', 7], ['clear', 3]],
  vocaloid: [['clear', 7], ['drizzle', 3]], chiptune: [['clear', 10]], dnb: [['rain', 9], ['mist', 1]], trap: [['drizzle', 4], ['clear', 4], ['mist', 2]], techno: [['mist', 6], ['rain', 4]], ambient: [['clear', 8], ['mist', 2]],
  electronica: [['dawn', 1]], twostep: [['mist', 8], ['drizzle', 2]], aria: [['clear', 7], ['drizzle', 3]], vesper: [['milky', 6], ['clear', 4]],
};
const AIR = { rain: { rain: 1 }, drizzle: { rain: 0.38 }, mist: { mist: 1, rain: 0.1 }, clear: { star: 1 }, dawn: { star: 0.18, mist: 0.3 }, aurora: { star: 0.7, aurora: 1 }, snow: { snow: 1, rain: 0.8 }, milky: { star: 1, milky: 1 } };
// 다섯 채의 높낮이가 그리는 선
const LINE = [[0.35, 0.8, 1, 0.55, 0.8], [1, 0.55, 0.2, 0.6, 0.95], [0.1, 0.35, 0.6, 0.8, 1], [1, 0.8, 0.55, 0.35, 0.15], [0.9, 0.25, 1, 0.2, 0.85], [0.2, 1, 0.3, 0.95, 0.25], [0.5, 0.65, 1, 0.65, 0.5]];
// 카메라가 솟는 길: 옆으로, 위로, 앞으로, 올려 보기(도)
const RISE = [[0.8, 14, -40, 11], [-0.8, 14, -40, 11], [0.25, 34, -30, 8], [-0.3, 4, -58, 13], [1.1, 8, -46, 12], [-1.1, 24, -36, 10]];
export function vary(key, genre) {
  const r = dice(key + '·' + genre), pick = (a) => a[Math.floor(r() * a.length)], rare = r(), list = SKY[genre] ?? SKY.house; let x = r() * list.reduce((a, b) => a + b[1], 0); const usual = list.find((b) => (x -= b[1]) < 0)?.[0] ?? list[0][0];
  const sky = rare < RARE / 2 ? 'snow' : rare < RARE ? 'milky' : usual, line = pick(LINE), rise = pick(RISE);
  return { key, sky, rare: rare < RARE, air: { rain: 0, snow: 0, star: 0, milky: 0, aurora: 0, mist: 0, ...AIR[sky] },
    towers: line.map((h, i) => ({ h: 13.0 + 3.8 * Math.min(1, Math.max(0, h + [-0.18, 0, 0.30, -0.05, 0][i] + (r() - 0.5) * 0.22)), q: [r(), r(), r(), r(), r(), r()] })),
    lay: [Math.floor(r() * 4), r() * Math.PI, 0.7 + r() * 0.7, r() * 6.28], sun: [(r() - 0.5) * 0.5, 0.045 + r() * 0.07, 0.85 + r() * 0.4], rise: rise.map((v, k) => (k ? v * (0.85 + 0.3 * r()) : v)), flare: Math.floor(r() * 5), show: Math.floor(r() * 4) };
}
