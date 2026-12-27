// 하늘의 일: 불꽃놀이(드롭과 가락), 비행기(다음 구간까지 남은 마디). 곡에서 일이 있을 때만 나온다.
import * as T from './lib/three.module.js';
import { U, AIR, G } from './look.js';
const N = 12, M = 38, OUT = `layout(location = 0) out vec4 o; layout(location = 1) out vec4 k;`;
export function sky(scene, tall) {
  const at = Array.from({ length: N }, () => new T.Vector4(0, 0, 0, 1e6)), how = Array.from({ length: N }, () => new T.Vector4(40, 0, 2, 0)); let next = 0, seed = 1;
  const g = new T.InstancedBufferGeometry(), I = new Float32Array(N * (M + 1) * 2); g.setAttribute('position', new T.BufferAttribute(new Float32Array([0, -1, 0, 1, -1, 0, 1, 1, 0, 0, 1, 0]), 3)); g.setIndex([0, 1, 2, 0, 2, 3]); for (let s = 0, i = 0; s < N; s++) for (let m = 0; m <= M; m++) I.set([s, m], i++ * 2); g.setAttribute('aI', new T.InstancedBufferAttribute(I, 2)); g.instanceCount = N * (M + 1);
  const m = new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.DoubleSide, uniforms: { ...U, uAt: { value: at }, uHow: { value: how } }, vertexShader: /* glsl */`${AIR} uniform vec4 uAt[${N}], uHow[${N}]; in vec2 aI; flat out vec3 vC; out vec2 q; flat out float vId;
float h(float x){ return fract(sin(x * 127.1) * 43758.5); }
void main(){
  int s = int(aI.x); vec4 A = uAt[s], B = uHow[s]; float t = uTime - A.w, m = aI.y; vec3 c = A.xyz, R = vec3(viewMatrix[0][0], viewMatrix[1][0], viewMatrix[2][0]), Y = vec3(viewMatrix[0][1], viewMatrix[1][1], viewMatrix[2][1]); vec2 a, b; float w = 0.0; vC = uLight[int(B.z)]; q = position.xy; vId = fract(m * 0.137 + aI.x * 0.31);
  if(m > ${M - 1}.5){ // 쏘아 올리는 꼬리: 음보다 먼저 오른다
    float r = t + 1.0; if(r > 0.0 && t < 0.0){ float y1 = 1.0 - (1.0 - r) * (1.0 - r), r0 = max(0.0, r - 0.20), y0 = 1.0 - (1.0 - r0) * (1.0 - r0), drop = c.y - (${G.toFixed(1)}) * 0.45; a = vec2(sin(r0 * 9.0) * 1.2, (y0 - 1.0) * drop); b = vec2(sin(r * 9.0) * 1.2, (y1 - 1.0) * drop); w = 1.5 * mix(0.15, 1.0, position.x); vC = mix(vC, vec3(1.0, 0.95, 0.8), 0.6); } }
  else if(t >= 0.0 && t < 1.9){
    float ring = m < 24.0 ? 1.0 : 0.52, n = m < 24.0 ? 24.0 : 14.0, an = (m + 0.35 * h(m + B.y)) / n * 6.28318 + B.y, sz = B.x * ring * (0.90 + 0.18 * h(m * 3.1 + B.y)), e1 = 1.0 - exp(-4.6 * t), e0 = 1.0 - exp(-4.6 * max(0.0, t - 0.17 - 0.10 * t)), fall = 9.0 * t * t; vec2 d = vec2(cos(an), sin(an));
    a = d * sz * e0 - vec2(0.0, fall * 0.8); b = d * sz * e1 - vec2(0.0, fall); float late = smoothstep(0.75, 0.9, t); // 끝은 점으로 끊긴다
    if(late > 0.5){ float dots = step(0.35, h(m * 7.7 + B.y)); a = b - normalize(b - a + 1e-4) * 2.0; w = 1.3 * dots * (1.0 - smoothstep(1.35, 1.9, t)); } else w = (ring > 0.9 ? 2.5 : 2.0) * mix(0.25, 1.0, position.x) * (1.0 - 0.3 * t);
    vC = t < 0.10 ? vec3(1.0, 0.97, 0.86) : ring > 0.9 ? mix(vC, vec3(1.0, 0.85, 0.7), 0.12) : mix(vC, vec3(1.0, 0.95, 0.80), 0.62); }
  w *= B.x / 50.0; vec2 d2 = b - a; float l = length(d2); vec2 u = l > 1e-4 ? d2 / l : vec2(1.0, 0.0), p = mix(a, b, position.x) + vec2(-u.y, u.x) * w * position.y + u * w * (position.x * 2.0 - 1.0) * 0.6; vec3 W = c + R * p.x + Y * p.y; gl_Position = w <= 0.0 ? vec4(2.0, 2.0, 2.0, 1.0) : projectionMatrix * viewMatrix * vec4(W, 1.0); }`,
    fragmentShader: /* glsl */`precision highp float; flat in vec3 vC; in vec2 q; flat in float vId; ${OUT} void main(){ o = vec4(vC, 1.0); k = vec4(0.5, 0.5, 0.35 + 0.6 * vId, 0.30); }` });
  const fire = new T.Mesh(g, m); fire.frustumCulled = false; fire.renderOrder = 1; scene.add(fire);
  // 비행기: 아주 멀고 높은 곳을 수평으로. 마천루의 꼭대기보다 늘 위에 있다.
  const P = [], tri = (...v) => { for (let i = 0; i < v.length; i += 2) P.push(v[i], v[i + 1], 0); }, body = [[-17, 0.9], [-15, 1.7], [12, 1.7], [16, 0.7], [17, -0.2], [14, -1.2], [-12, -1.1]]; for (let i = 1; i < body.length - 1; i++) tri(...body[0], ...body[i], ...body[i + 1]); tri(-17, 1.2, -13, 1.2, -18.5, 7); tri(-17, 7, -18.5, 7, -13, 1.2); tri(4, 0, -3, 0, -9, -4.2); tri(-6, -4.2, -9, -4.2, 4, 0);
  const pg = new T.BufferGeometry(); pg.setAttribute('position', new T.Float32BufferAttribute(P, 3)); const pm = new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.DoubleSide, uniforms: U, vertexShader: `out vec2 q; void main(){ q = position.xy; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`, fragmentShader: /* glsl */`${AIR} in vec2 q; ${OUT} void main(){ vec3 c = mix(mix(uSky[2], vec3(0.86, 0.92, 0.90), 0.62), uWarm[0], uHot * 0.6); if(q.y < 0.1) c *= 0.72; if(abs(q.y - 0.75) < 0.32 && q.x > -11.0 && q.x < 12.0) c = mix(c, uLight[1], step(0.45, fract(q.x * 0.5))); o = vec4(c, 1.0); k = vec4(0.5, 0.5, 0.83, 0.25); }` });
  const plane = new T.Group(), hull = new T.Mesh(pg, pm); plane.add(hull); const lamp = (x, y, c) => { const l = new T.Mesh(new T.CircleGeometry(1.7, 10), new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.DoubleSide, uniforms: { c: { value: new T.Vector3(...c) } }, vertexShader: `void main(){ gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`, fragmentShader: `precision highp float; uniform vec3 c; ${OUT} void main(){ o = vec4(c, 1.0); k = vec4(0.5, 0.5, 0.83, 0.0); }` })); l.position.set(x, y, 1); plane.add(l); return l; }, red = lamp(-18, 8, [1, 0.32, 0.24]), white = lamp(-2, -1.5, [1, 0.97, 0.88]); plane.scale.setScalar(tall ? 1.5 : 1.75); plane.visible = false; plane.traverse((x) => (x.frustumCulled = false)); scene.add(plane);
  let lit = 0;
  return { plane, at, how,
    /** when에 터진다. 꼬리는 그 1초 앞부터. x -1~1, up 0~1 */
    shoot(when, x, up, size, tone) { const z = tall ? -700 : -760, w = tall ? 200 : 610; at[next].set(x * w, (tall ? 10 : 0) + up * (tall ? 95 : 62), z - (next % 3) * 26, when); how[next].set(size, (seed = (seed * 16807) % 2147483647) / 3e8, tone, 0); next = (next + 1) % N; },
    update(t, cam, far, still) { // far = 구간의 어디쯤 0~1, null이면 비행기 없음
      let best = 0; U.uFire.value.w = 0; at.forEach((a, i) => { const x = t - a.w, e = x >= 0 && x < 1.1 ? Math.exp(-x * 3.2) : 0; if (e > best) { best = e; U.uFire.value.set(a.x, a.z, how[i].z, e * (still ? 0.35 : 1) * Math.min(1, how[i].x / 80)); } });
      plane.visible = far !== null; if (far === null) return; const half = Math.atan(Math.tan((cam.fov / 2) * Math.PI / 180) * cam.aspect) + 0.03, az = -half + 2 * half * far, el = (tall ? 7.6 : 6.1) * Math.PI / 180, R = 1750; plane.position.set(cam.position.x + Math.tan(az) * R, cam.position.y + Math.tan(el) * R * (1 / Math.cos(az)), cam.position.z - R); plane.rotation.set(0, 0, 0); red.visible = t % 1.2 < 0.6; white.visible = (t + 0.5) % 1.2 < 0.6; } };
}
