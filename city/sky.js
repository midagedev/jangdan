// 하늘의 일: 불꽃놀이(드롭과 가락), 비행기(다음 구간까지 남은 마디). 곡에서 일이 있을 때만 나온다.
import * as T from './lib/three.module.js';
import { U, AIR, G } from './look.js';
const N = 48, M = 133, SEG = 7, OUT = `layout(location = 0) out vec4 o; layout(location = 1) out vec4 k;`;
export const PEONY = 0, WILLOW = 1, RING = 2, PALM = 3, CRACKLE = 4, FAN = 5;
export function sky(scene, tall) {
  const at = Array.from({ length: N }, () => new T.Vector4(0, 0, 0, 1e6)), how = Array.from({ length: N }, () => new T.Vector4(40, 0, 2, 0)); let next = 0, seed = 1;
  // 불티 하나가 휘는 띠 하나다. 띠는 불티가 방금 지나온 길을 따라 놓여, 떨어지면 저절로 늘어진다.
  const g = new T.InstancedBufferGeometry(), I = new Float32Array(N * M * 2), V = [], X = []; for (let i = 0; i <= SEG; i++) V.push(i / SEG, -1, 0, i / SEG, 1, 0); for (let i = 0; i < SEG; i++) X.push(i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 1, i * 2 + 3, i * 2 + 2);
  g.setAttribute('position', new T.BufferAttribute(new Float32Array(V), 3)); g.setIndex(X); for (let s = 0, i = 0; s < N; s++) for (let m = 0; m < M; m++) I.set([s, m], i++ * 2); g.setAttribute('aI', new T.InstancedBufferAttribute(I, 2)); g.instanceCount = N * M;
  const m = new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.DoubleSide, uniforms: { ...U, uAt: { value: at }, uHow: { value: how } }, vertexShader: /* glsl */`${AIR} uniform vec4 uAt[${N}], uHow[${N}]; in vec2 aI; out vec3 vC; out vec3 q; flat out float vId;
float h(float x){ return fract(sin(x * 127.1) * 43758.5); }
vec2 go(vec2 d, float sz, float k, float g, float t){ t = max(t, 0.0); return d * sz * (1.0 - exp(-k * t)) - vec2(0.0, g * (t - (1.0 - exp(-1.6 * t)) / 1.6)); }
void main(){
  int s = int(aI.x), kind = int(uHow[s].w); vec4 A = uAt[s], B = uHow[s]; float t = uTime - A.w, m = aI.y, sd = B.y, r1 = h(m * 1.7 + sd), r2 = h(m * 3.3 + sd * 1.3), x = position.x; gl_Position = vec4(2.0, 2.0, 2.0, 1.0); if(t < -1.1 || t > 4.6) return;
  vec3 c = A.xyz, R = vec3(viewMatrix[0][0], viewMatrix[1][0], viewMatrix[2][0]), Y = vec3(viewMatrix[0][1], viewMatrix[1][1], viewMatrix[2][1]), ca = uLight[int(B.z)], cb = uLight[int(mod(B.z + 1.0 + floor(h(sd) * 3.0), 5.0))], gold = mix(vec3(1.0, 0.76, 0.36), vec3(1.0, 0.95, 0.72), uHot), white = vec3(1.0, 0.97, 0.87); vec2 p, e; float w = 0.0, life = 2.0, big = B.x / 110.0; vC = ca; vId = fract(aI.x * 0.31); q = vec3(position.xy, 0.0);
  if(m > ${M - 2}.5){ // 쏘아 올리는 꼬리: 음보다 먼저 오른다
    if(t >= 0.0 || kind == 5) return; float r = t + 1.05, u = clamp(r - 0.30 * (1.0 - x), 0.0, 1.05) / 1.05, u2 = u + 0.01, drop = c.y - (${G.toFixed(1)}) * 0.45; p = vec2(sin(u * 11.0 + sd) * 2.0 * (1.0 - u), (u * (2.0 - u) - 1.0) * drop); e = vec2(sin(u2 * 11.0 + sd) * 2.0 * (1.0 - u2), (u2 * (2.0 - u2) - 1.0) * drop); w = 2.0 * mix(0.1, 1.0, x); vC = mix(gold, white, x); }
  else { if(t < 0.0) return;
    // 공 위에 고르게 흩은 방향
    float n = ${M - 1}.0, y = 1.0 - 2.0 * (m + 0.5) / n, a = m * 2.39996 + sd, rr = sqrt(1.0 - y * y); vec3 dir = vec3(cos(a) * rr, y, sin(a) * rr); float tl = h(sd * 2.1) * 6.283; dir.yz = mat2(cos(tl), -sin(tl), sin(tl), cos(tl)) * dir.yz;
    float sz = B.x * (0.92 + 0.14 * r1), k = 3.4, grav = 26.0, trail = 0.34, th = 1.9; vec3 col = ca; vec2 d = dir.xy;
    if(kind == 0){ if(m >= 92.0){ sz *= 0.50; col = cb; } else col = ca; }
    else if(kind == 1){ if(m >= 84.0) return; sz *= 1.06; k = 2.0; grav = 62.0; trail = 1.05; life = 3.9; th = 2.0; col = gold; d.y = d.y * 0.8 + 0.18; }
    else if(kind == 2){ if(m < 56.0){ float an = m / 56.0 * 6.28318, ti = (h(sd * 4.0) - 0.5) * 1.3; vec2 o2 = vec2(cos(an), sin(an) * 0.34); d = mat2(cos(ti), sin(ti), -sin(ti), cos(ti)) * o2 * 1.32; sz = B.x; col = cb; th = 2.3; } else sz *= 0.62; }
    else if(kind == 3){ if(m >= 15.0) return; float an = (m + 0.6 * r1) / 15.0 * 6.28318; d = vec2(cos(an), sin(an) * 0.9 + 0.22) * (0.80 + 0.28 * r2); k = 2.4; grav = 48.0; trail = 0.85; life = 2.8; th = 5.4; col = mix(gold, ca, 0.45); }
    else if(kind == 4){ sz *= 0.96; k = 3.0; trail = 0.20; life = 3.1; col = mix(gold, white, 0.35 * r2); th = 1.6; }
    else { if(m >= 34.0) return; float an = (m / 33.0 - 0.5) * 1.25; d = vec2(sin(an), cos(an)); sz = B.x * (0.62 + 0.50 * r1); k = 1.9; grav = 52.0; trail = 0.55; life = 1.9; th = 2.9; col = mix(ca, gold, step(0.55, r2)); }
    float tt = t - 0.05 * r2, late = smoothstep(0.50, 1.0, tt / life), u = tt - trail * (1.0 - x) * (0.55 + 0.45 * smoothstep(0.0, 0.5, tt)); if(tt > life) return;
    p = go(d, sz, k, grav, u); e = go(d, sz, k, grav, u + 0.02);
    w = th * 1.05 * pow(sin(3.14159 * pow(mix(0.03, 0.985, x), 1.9)), 0.75) * (0.78 + 0.30 * dir.z) * (1.0 - 0.55 * late); q.z = late;
    // 끝에는 깜박이며 하나씩 꺼진다. 탁탁이는 흰 점으로 튄다.
    float blink = h(m * 5.1 + floor(uTime * 15.0) * 0.37 + sd); if(blink < late * 0.95) w = 0.0; if(kind == 4 && tt > 0.75){ float on = step(0.62, blink); w = on * 3.0 * sin(3.14159 * mix(0.05, 0.95, x)) * (1.0 - 0.5 * late); p = go(d, sz, k, grav, tt) + vec2(h(floor(uTime * 15.0) + m), h(floor(uTime * 15.0) * 1.3 + m)) * 9.0 + vec2((x - 0.5) * 6.0, 0.0); e = p + vec2(1.0, 0.0); col = white; q.z = 0.0; }
    vC = t < 0.09 ? white : mix(col * 0.86, mix(col, white, 0.55), smoothstep(0.55, 1.0, x)); w *= max(0.7, big); }
  if(w <= 0.0) return; vec2 dd = e - p; float l = length(dd); dd = l > 1e-4 ? dd / l : vec2(1.0, 0.0); p += vec2(-dd.y, dd.x) * w * position.y; gl_Position = projectionMatrix * viewMatrix * vec4(c + R * p.x + Y * p.y, 1.0); }`,
    fragmentShader: /* glsl */`precision highp float; in vec3 vC; in vec3 q; flat in float vId; ${OUT} void main(){ if(q.z > 0.12 && fract(q.x * 6.0) < q.z * 0.8) discard; o = vec4(vC, 1.0); k = vec4(0.5, 0.5, 0.35 + 0.5 * vId, 0.16); }` });
  const fire = new T.Mesh(g, m); fire.frustumCulled = false; fire.renderOrder = 1; scene.add(fire);
  // 비행기: 아주 멀고 높은 곳을 수평으로. 마천루의 꼭대기보다 늘 위에 있다.
  const P = [], tri = (...v) => { for (let i = 0; i < v.length; i += 2) P.push(v[i], v[i + 1], 0); }, body = [[-17, 0.9], [-15, 1.7], [12, 1.7], [16, 0.7], [17, -0.2], [14, -1.2], [-12, -1.1]]; for (let i = 1; i < body.length - 1; i++) tri(...body[0], ...body[i], ...body[i + 1]); tri(-17, 1.2, -13, 1.2, -18.5, 7); tri(-17, 7, -18.5, 7, -13, 1.2); tri(4, 0, -3, 0, -9, -4.2); tri(-6, -4.2, -9, -4.2, 4, 0);
  const pg = new T.BufferGeometry(); pg.setAttribute('position', new T.Float32BufferAttribute(P, 3)); const pm = new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.DoubleSide, uniforms: U, vertexShader: `out vec2 q; void main(){ q = position.xy; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`, fragmentShader: /* glsl */`${AIR} in vec2 q; ${OUT} void main(){ vec3 c = mix(mix(uSky[2], vec3(0.86, 0.92, 0.90), 0.62), uWarm[0], uHot * 0.6); if(q.y < 0.1) c *= 0.72; if(abs(q.y - 0.75) < 0.32 && q.x > -11.0 && q.x < 12.0) c = mix(c, uLight[1], step(0.45, fract(q.x * 0.5))); o = vec4(c, 1.0); k = vec4(0.5, 0.5, 0.83, 0.25); }` });
  const plane = new T.Group(), hull = new T.Mesh(pg, pm); plane.add(hull); const lamp = (x, y, c) => { const l = new T.Mesh(new T.CircleGeometry(1.7, 10), new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.DoubleSide, uniforms: { c: { value: new T.Vector3(...c) } }, vertexShader: `void main(){ gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`, fragmentShader: `precision highp float; uniform vec3 c; ${OUT} void main(){ o = vec4(c, 1.0); k = vec4(0.5, 0.5, 0.83, 0.0); }` })); l.position.set(x, y, 1); plane.add(l); return l; }, red = lamp(-18, 8, [1, 0.32, 0.24]), white = lamp(-2, -1.5, [1, 0.97, 0.88]); plane.scale.setScalar(tall ? 1.5 : 1.75); plane.visible = false; plane.traverse((x) => (x.frustumCulled = false)); scene.add(plane);
  let lit = 0;
  return { plane, at, how,
    /** when에 터진다. 꼬리는 그 1초 앞부터. x -1~1, up 0~1, kind는 위의 여섯. FAN은 지붕 위에서 솟는다. */
    shoot(when, x, up, size, tone, kind = PEONY) { const z = tall ? -700 : -760, w = tall ? 200 : 610, y = kind === FAN ? -70 : (tall ? 10 : 0) + up * (tall ? 150 : 105); at[next].set(x * w, y, z - (next % 4) * 22, when); how[next].set(size * (tall ? 0.72 : 1), (seed = (seed * 16807) % 2147483647) / 3e8, tone % 5, kind); next = (next + 1) % N; },
    update(t, cam, far, still) { // far = 구간의 어디쯤 0~1, null이면 비행기 없음
      let best = 0; U.uFire.value.w = 0; at.forEach((a, i) => { const x = t - a.w, e = x >= 0 && x < 1.1 ? Math.exp(-x * 3.2) : 0; if (e > best) { best = e; U.uFire.value.set(a.x, a.z, how[i].z, e * (still ? 0.35 : 1) * Math.min(1, how[i].x / 80)); } });
      plane.visible = far !== null; if (far === null) return; const half = Math.atan(Math.tan((cam.fov / 2) * Math.PI / 180) * cam.aspect) + 0.03, az = -half + 2 * half * far, el = (tall ? 7.6 : 6.1) * Math.PI / 180, R = 1750; plane.position.set(cam.position.x + Math.tan(az) * R, cam.position.y + Math.tan(el) * R * (1 / Math.cos(az)), cam.position.z - R); plane.rotation.set(0, 0, 0); red.visible = t % 1.2 < 0.6; white.visible = (t + 0.5) % 1.2 < 0.6; } };
}
