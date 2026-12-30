// 색과 날씨. 장르마다 하늘 셋, 땅, 건물 셋, 불빛 다섯, 터질 때의 하늘 셋. 고른 색이 곧 보이는 색이다.
import * as T from './lib/three.module.js';
import { NIGHT } from './ink.js';
export const LOOK = {
  house:      [['#123c4e', '#1b5563', '#2c6f74'], '#0f2c37', ['#2a5964', '#17343e', '#3d7680'], ['#ff8a3d', '#ffd166', '#ff6b57', '#9be0c0', '#fff0c2'], ['#7d3b4c', '#c95b43', '#f0a052']],
  electronica:[['#7a6a70', '#b58a72', '#ecc28c'], '#4f3f3a', ['#94786a', '#5f4a45', '#b8977e'], ['#ffb03f', '#ffdc8e', '#ff8f52', '#fff1cf', '#fff8e6'], ['#a8604a', '#e79a55', '#ffdf9e']],
  twostep:    [['#11121c', '#1f2133', '#383b52'], '#0e0f18', ['#30334a', '#191b29', '#464a64'], ['#f3e7b0', '#86a9cf', '#c7b2e2', '#f0b94a', '#fbf8ec'], ['#2f2a48', '#6b5a80', '#c2a3a8']],
  aria:       [['#16203f', '#2f4468', '#7d93a6'], '#121a33', ['#3b4f74', '#212e4f', '#566c90'], ['#ffb59a', '#fff0d2', '#8fe3dc', '#ffd98a', '#f7fbff'], ['#4b5f94', '#c58a96', '#ffd9b5']],
  vesper:     [['#12142e', '#262a55', '#4d4b7c'], '#0e1026', ['#33376a', '#1b1e42', '#50548c'], ['#ffe6a8', '#c9d6ff', '#f0b7d6', '#9fd8e8', '#fffaf0'], ['#3a3568', '#7d6aa6', '#e3b9cf']],
  lofi:       [['#1a2f4a', '#27425f', '#3c5a74'], '#13263a', ['#3a5673', '#213650', '#52708b'], ['#ffc36b', '#f6a55f', '#ffe3a3', '#9cc7e8', '#fff0c2'], ['#4a4568', '#8a5f73', '#d99a77']],
  synthwave:  [['#241a4a', '#4a2468', '#86306f'], '#1b1438', ['#45307a', '#271b4e', '#6446a0'], ['#ff5fa8', '#5ce1ff', '#ffd166', '#b98cff', '#ffe9f6'], ['#7b1f6d', '#e0487a', '#ff9d5c']],
  dubstep:    [['#0e2a26', '#174338', '#2a5f45'], '#0a201d', ['#25523f', '#133027', '#3b7556'], ['#c6ff4d', '#5cffb0', '#ffe14d', '#7de0ff', '#f4ffd1'], ['#3c6b1f', '#8fae2c', '#e6e35a']],
  futurebass: [['#45366e', '#7a4f8c', '#c9749a'], '#33295a', ['#6b5596', '#433368', '#8d74b8'], ['#ff9ecb', '#9ef0ff', '#ffe48a', '#c3b1ff', '#fff4e0'], ['#c25a94', '#ff9a9a', '#ffd9a0']],
  trance:     [['#0d2358', '#17408a', '#2a6bb4'], '#0b1c45', ['#25529b', '#132e62', '#3f76c4'], ['#6ff2ff', '#ffe66b', '#ff8ad4', '#9dffcf', '#f2fbff'], ['#2b4bb8', '#5a8df0', '#c5ecff']],
  dnb:        [['#34191f', '#5a2428', '#8a3a30'], '#261216', ['#66343a', '#3b1c22', '#874a4c'], ['#ff6b4a', '#ffd166', '#ffb38a', '#8fd6d0', '#fff0dc'], ['#8f2a24', '#db5a2f', '#ffb04d']],
  techno:     [['#1a1f24', '#2b3238', '#454d52'], '#13171b', ['#414b52', '#252c32', '#5c686f'], ['#ff4d3d', '#f2efe4', '#ffb545', '#a5bcc4', '#ffffff'], ['#5b1f1c', '#a53427', '#ef6a42']],
  trap:       [['#2c1836', '#4a2650', '#6f3a5f'], '#201128', ['#553263', '#311b3c', '#74497f'], ['#ffc845', '#ff7a5c', '#ffe3a0', '#c39bff', '#fff3d6'], ['#6d2850', '#b8473f', '#f2b04a']],
  ambient:    [['#2f4f55', '#4d7274', '#7e9d94'], '#274247', ['#567a7b', '#365456', '#749793'], ['#ffe9b0', '#d7f5e6', '#ffd0a6', '#b7e3ea', '#ffffff'], ['#7c8f86', '#c4b494', '#f0d9ae']],
  chiptune:   [['#1c2f1f', '#33542c', '#5d8038'], '#15251a', ['#41663a', '#263f27', '#5e874e'], ['#fff06a', '#8dff6a', '#ff8f5c', '#7be8e0', '#ffffe0'], ['#4d7a2a', '#b2b83a', '#ffe36a']],
  vocaloid:   [['#0f4a58', '#1f7680', '#57aaa2'], '#0d3944', ['#2f7f88', '#194d57', '#4aa3a6'], ['#ff7fae', '#7ffff0', '#ffe27a', '#c0b0ff', '#ffffff'], ['#c2577f', '#ff8f8f', '#ffd98f']],
};
export const raw = (s) => new T.Vector3(...[1, 3, 5].map((k) => parseInt(s.slice(k, k + 2), 16) / 255));
const v3 = (n) => ({ value: Array.from({ length: n }, () => new T.Vector3()) });
/** 도시의 모든 것이 함께 쓰는 값. */
export const U = {
  uSky: v3(3), uEarth: { value: new T.Vector3() }, uFace: v3(3), uLight: v3(5), uWarm: v3(3),
  uTime: { value: 0 }, uHot: { value: 0 }, uNight: { value: 0 }, uBeat: { value: 0 }, uBass: { value: 0 }, uNote: { value: 0 }, uNoteOn: { value: 0 },
  uWave: { value: Array.from({ length: 6 }, () => new T.Vector4()) },   // x, z, 반지름, 세기
  uKick: { value: new T.Vector4() }, uRise: { value: 1 }, uLife: { value: null }, uSides: { value: 2 }, uCalm: { value: 0.4 }, uCount: { value: [0, 0, 0, 0, 0] }, uGrow: { value: [1, 1, 1, 1, 1] }, uSolo: { value: new T.Vector2(-1, 0) }, uFire: { value: new T.Vector4() }, uTall: { value: 1 }, uSnow: { value: 0 }, uOut: { value: 0 }, uMist: { value: 0 }, uStar: { value: 0 }, uMilky: { value: 0 }, uAurora: { value: 0 }, uMeteor: { value: -99 }, uSun: { value: new T.Vector3(0.05, 0.075, 1) }, uLay: { value: new T.Vector4(0, 0, 1, 0) }, uDark: { value: 1e5 }, uBreath: { value: 0 }, uFrom: { value: new T.Vector2() }, uBrush: NIGHT.uBrush,
};
export function paint(name) { const [s, e, f, l, w] = LOOK[name]; s.forEach((c, i) => U.uSky.value[i].copy(raw(c))); U.uEarth.value.copy(raw(e)); f.forEach((c, i) => U.uFace.value[i].copy(raw(c))); l.forEach((c, i) => U.uLight.value[i].copy(raw(c))); w.forEach((c, i) => U.uWarm.value[i].copy(raw(c))); }
export const G = -262, TURN = 0, PX = 18, PZ = 15;             // 땅의 높이, 길의 기울기, 블록의 간격
export const AIR = /* glsl */`
precision highp float; precision highp int;
uniform vec3 uSky[3], uEarth, uFace[3], uLight[5], uWarm[3]; uniform float uTime, uHot, uNight, uBeat, uBass, uRise, uTall, uNote, uNoteOn, uDark, uSnow, uOut, uMist; uniform vec2 uSolo; uniform vec4 uWave[6], uKick, uFire; uniform vec2 uFrom; uniform sampler2D uBrush;
const float GY = ${G.toFixed(1)}; const mat2 GRID = mat2(${Math.cos(TURN).toFixed(5)}, ${Math.sin(TURN).toFixed(5)}, ${(-Math.sin(TURN)).toFixed(5)}, ${Math.cos(TURN).toFixed(5)});
float h1(vec2 p){ p = fract(p * vec2(0.1031, 0.1030) + 0.17); p += dot(p, p.yx + 33.33); return fract((p.x + p.y) * p.x * 43.7); }
// 길을 따라 잰 거리: 둥근 마름모로 퍼진다.
float walk(vec2 a, vec2 b){ vec2 d = abs(GRID * (a - b)); return mix(d.x + d.y, length(d), 0.62); }
// x = 이 자리에 불이 들어왔는가(0~1), y = 지금 물결이 지나가는가
vec2 power(vec2 p, float n){
  float lit = step(length(p - uFrom) + n * 40.0, uDark), ring = 0.0, got = 0.0;
  for(int i = 0; i < 6; i++){ vec4 w = uWave[i]; if(w.z <= 0.0) continue; float d = walk(p, w.xy) + n * 14.0, in1 = step(d, w.z); got += in1 * (i == 5 ? 1.0 : 0.17); ring = max(ring, in1 * step(w.z - (16.0 + w.z * 0.06), d) * w.w); }
  float k = walk(p, uKick.xy); ring = max(ring, step(k, uKick.z) * step(uKick.z - 13.0, k) * uKick.w);
  return vec2(max(lit, sqrt(min(got, 1.0))) * (1.0 - 0.88 * uOut * (1.0 - uHot)), ring);
}
vec3 dusk(vec3 c){ return mix(c, c * vec3(0.50, 0.58, 0.72), uNight); }
vec3 fogTone0(){ return mix(mix(uSky[1], uSky[2], 0.35), mix(uWarm[1], uWarm[2], 0.72) * vec3(1.04, 1.02, 0.98), uHot); }
vec3 fogTone(){ return dusk(fogTone0()); }
vec3 air(vec3 c, vec3 p){ float d = length(p - cameraPosition), lo = smoothstep(GY + 95.0, GY, p.y); c = mix(c, mix(uSky[1], fogTone(), 0.5), lo * 0.22); return mix(c, fogTone(), smoothstep(mix(380.0, 190.0, uMist), mix(1500.0, 1050.0, uMist), d) * 0.92); }
`;
