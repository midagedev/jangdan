// 건반과 패드, 그리로 떨어지는 음, 뒤로 물러나는 소리의 산을 그리는 붓. 음악을 모른다. 외부 라이브러리 없음.
//
// x는 오른쪽, y는 위, z는 보는 사람 쪽. z=0이 음이 울리는 선이고 건반은 0에서 KEYS까지, 음은 음수 쪽에서 온다.
const HEAD = `#version 300 es
precision highp float; precision highp int;`;
const WAVE = `
uniform vec2 K[6];
float swell(float z){ if(z>.01||z<-60.) return 0.; float y=0.; for(int i=0;i<6;i++){ float d=(-z-K[i].x*34.)/2.4; y+=K[i].y*exp(-K[i].x*2.8)*exp(-d*d)*.55; } return y; }`;
const BOX_V = `${HEAD}
layout(location=0) in vec3 p; layout(location=1) in vec3 n; layout(location=2) in vec4 A; layout(location=3) in vec4 B; layout(location=4) in vec3 C;
uniform mat4 M; uniform int pass; out vec3 col; ${WAVE}
void main(){
  float o=pass==1?.075:0., z=mix(A.z-o,A.w+o,p.z), up=B.w>.5?0.:swell(z), y=mix(B.x,B.y+o,p.y)+up; vec3 w=vec3(mix(A.x-o,A.y+o,p.x),y,z);
  if(pass==2){ float h=y-up; w.x+=h*.5; w.z-=h*.35; w.y=.015+up; }
  float s=n.y>.5?1.:n.z>.5?.7:.55; col=C*mix(s,1.,B.z); gl_Position=M*vec4(w,1.);
}`;
const FLAT_F = `${HEAD}
in vec3 col; uniform vec3 tint; uniform int pass; out vec4 o; void main(){ o=vec4(pass>0?tint:col,1.); }`;
const RAW_V = `${HEAD}
layout(location=0) in vec3 p; layout(location=1) in vec3 c; uniform mat4 M; uniform int pass; out vec3 col; void main(){ col=c; gl_Position=M*vec4(p,1.); }`;
const FLOOR_V = `${HEAD}
layout(location=0) in vec3 p; uniform mat4 M; out vec3 q; ${WAVE}
void main(){ q=p; gl_Position=M*vec4(p.x,swell(p.z)-.0,p.z,1.); }`;
const FLOOR_F = `${HEAD}
in vec3 q; uniform vec3 disc, ink; uniform float unit, shift, fine; out vec4 o;
float line(float x,float w){ float f=fwidth(x); return f>.45?0.:1.-smoothstep(w,w+1.4,abs(x-floor(x+.5))/max(f,1e-5)); }
void main(){ float b=-q.z/unit+shift; vec3 c=mix(disc,ink,q.y); c=mix(c,ink,.13*line(b*4.,.2)); if(fine>0.) c=mix(c,ink,.09*line(b*16.,.1)); c=mix(c,ink,.5*line(b,.8)); o=vec4(c,1.); }`;
const make = (gl, v, f) => {
  const p = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) { const h = gl.createShader(t); gl.shaderSource(h, s); gl.compileShader(h); if (!gl.getShaderParameter(h, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(h)); gl.attachShader(p, h); }
  gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
  const u = {}; for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(p, i).name.replace('[0]', ''); u[n] = gl.getUniformLocation(p, n); } return { p, u };
};
const box = (segs) => {
  const v = [], quad = (a, b, c, d, n) => { for (const x of [a, b, c, a, c, d]) v.push(...x, ...n); };
  for (let i = 0; i < segs; i++) { const a = i / segs, b = (i + 1) / segs; quad([0, 1, b], [1, 1, b], [1, 1, a], [0, 1, a], [0, 1, 0]); quad([0, 0, a], [0, 0, b], [0, 1, b], [0, 1, a], [-1, 0, 0]); quad([1, 0, b], [1, 0, a], [1, 1, a], [1, 1, b], [1, 0, 0]); }
  quad([0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1], [0, 0, 1]); quad([1, 0, 0], [0, 0, 0], [0, 1, 0], [1, 1, 0], [0, 0, -1]); return new Float32Array(v);
};
export const KEYS = 6.2;
export class Board {
  constructor(canvas) {
    const gl = (this.gl = canvas.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'high-performance' })); if (!gl) throw new Error('This page needs WebGL 2');
    this.canvas = canvas; this.boxes = make(gl, BOX_V, FLAT_F); this.raw = make(gl, RAW_V, FLAT_F); this.floor = make(gl, FLOOR_V, FLOOR_F);
    this.notes = this.#mesh(box(6), 2400); this.keys = this.#mesh(box(1), 400); this.land = this.#mesh(box(1), 3000);
    const loose = (n, size, parts) => { const vao = gl.createVertexArray(), b = gl.createBuffer(); gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, b); let o = 0; parts.forEach((s, i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, s, gl.FLOAT, false, size * 4, o * 4); o += s; }); return { vao, b, n: 0 }; };
    this.ground = loose(0, 3, [3]); this.line = loose(0, 6, [3, 3]); gl.enable(gl.DEPTH_TEST); this.M = new Float32Array(16); this.kicks = new Float32Array(12);
  }
  #mesh(v, most) {
    const gl = this.gl, vao = gl.createVertexArray(); gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, v, gl.STATIC_DRAW);
    for (const [i, o] of [[0, 0], [1, 12]]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 24, o); }
    const b = gl.createBuffer(), data = new Float32Array(most * 11); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data.byteLength, gl.DYNAMIC_DRAW);
    for (const [i, s, o] of [[2, 4, 0], [3, 4, 16], [4, 3, 32]]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, s, gl.FLOAT, false, 44, o); gl.vertexAttribDivisor(i, 1); }
    return { vao, b, data, n: 0, verts: v.length / 6, add(x0, x1, z0, z1, y0, y1, c, flat = 0, calm = 0) { if (this.n >= most) return; const d = this.data; let k = this.n++ * 11; d[k++] = x0; d[k++] = x1; d[k++] = z0; d[k++] = z1; d[k++] = y0; d[k++] = y1; d[k++] = flat; d[k++] = calm; d[k++] = c[0]; d[k++] = c[1]; d[k] = c[2]; } };
  }
  /** 바닥: [x0, x1, 어두운 정도] 줄들. */
  pave(strips, far) { const gl = this.gl, v = [], R = 70; for (const [a, b, d] of strips) for (let i = 0; i < R; i++) { const p = -(far * i) / R, q = -(far * (i + 1)) / R; v.push(a, d, p, b, d, p, b, d, q, a, d, p, b, d, q, a, d, q); } gl.bindBuffer(gl.ARRAY_BUFFER, this.ground.b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(v), gl.STATIC_DRAW); this.ground.n = v.length / 3; }
  size() { const c = this.canvas, d = Math.min(2, devicePixelRatio || 1), w = Math.max(1, Math.round(c.clientWidth * d)), h = Math.max(1, Math.round(c.clientHeight * d)); if (c.width !== w || c.height !== h) { c.width = w; c.height = h; } }
  /** tilt: 1.57이면 바로 위. half: 앞 모서리에서 보여야 할 반폭. depth: 펼친 판에서 보여야 할 깊이(0이면 앞만 맞춘다). */
  look(tilt, half, depth, zoom = 1) {
    const W = this.canvas.clientWidth || 1, H = this.canvas.clientHeight || 1, A = W / H, f = 1 / Math.tan(0.36), s = Math.sin(tilt), c = Math.cos(tilt), n = 1, z = 400, P2 = (z + n) / (n - z), P3 = (2 * z * n) / (n - z);
    const tz = depth ? KEYS - depth / 2 : -4; let D = (half * f) / A / 0.985 + (KEYS - tz) * c; if (depth) D = Math.max(D, ((depth / 2) * s * f) / 0.965 + (depth / 2) * c); D /= zoom;
    const V = [1, 0, 0, 0, c, s, 0, -s, c], P0 = f / A, M = this.M; for (let i = 0; i < 3; i++) { const x = V[i * 3], y = V[i * 3 + 1], w = V[i * 3 + 2]; M[i * 4] = P0 * x; M[i * 4 + 1] = f * y; M[i * 4 + 2] = P2 * w; M[i * 4 + 3] = -w; }
    M[12] = 0; M[13] = f * s * tz; M[14] = P2 * (-c * tz - D) + P3; M[15] = c * tz + D;
    // 앞 모서리를 화면 아래에 붙인다.
    const y = KEYS, cy = (M[9] * y + M[13]) / (M[11] * y + M[15]), up = (depth ? 0 : 1) * (-0.975 - cy); for (let i = 0; i < 4; i++) M[i * 4 + 1] += up * M[i * 4 + 3]; this.up = up; this.eye = { D, s, c, f, A, W, H, tz };
  }
  spot(x, y) { const { D, s, c, f, A, W, H, tz } = this.eye, X = ((2 * x) / W - 1) / (f / A), Y = (1 - (2 * y) / H - this.up) / f, d = [X, Y * c - s, -Y * s - c], oy = D * s, oz = tz + D * c; if (d[1] > -1e-4) return null; const t = -oy / d[1]; return { x: d[0] * t, z: oz + d[2] * t }; }
  place(x, y, z) { const M = this.M, g = (i) => M[i] * x + M[4 + i] * y + M[8 + i] * z + M[12 + i], w = g(3); return [((g(0) / w + 1) / 2) * this.eye.W, ((1 - g(1) / w) / 2) * this.eye.H]; }
  clear() { this.notes.n = this.keys.n = this.land.n = 0; }
  #use(q, pass = 0, tint) { const gl = this.gl; gl.useProgram(q.p); gl.uniformMatrix4fv(q.u.M, false, this.M); if (q.u.K) gl.uniform2fv(q.u.K, this.kicks); if (q.u.pass) gl.uniform1i(q.u.pass, pass); if (q.u.tint && tint) gl.uniform3fv(q.u.tint, tint); }
  #put(m) { const gl = this.gl; gl.bindBuffer(gl.ARRAY_BUFFER, m.b); gl.bufferSubData(gl.ARRAY_BUFFER, 0, m.data, 0, m.n * 11); }
  #draw(m) { if (!m.n) return; const gl = this.gl; gl.bindVertexArray(m.vao); gl.drawArraysInstanced(gl.TRIANGLES, 0, m.verts, m.n); }
  draw(col, { unit, shift, fine }, wave) {
    const gl = this.gl; this.size(); gl.viewport(0, 0, this.canvas.width, this.canvas.height); gl.clearColor(...col.sky, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); for (const m of [this.notes, this.keys, this.land]) this.#put(m); gl.disable(gl.CULL_FACE);
    this.#use(this.boxes); this.#draw(this.land); const F = this.floor; this.#use(F); gl.uniform3fv(F.u.disc, col.disc); gl.uniform3fv(F.u.ink, col.ink); gl.uniform1f(F.u.unit, unit); gl.uniform1f(F.u.shift, shift); gl.uniform1f(F.u.fine, fine ? 1 : 0); gl.bindVertexArray(this.ground.vao); gl.drawArrays(gl.TRIANGLES, 0, this.ground.n);
    this.#use(this.boxes, 2, col.disc.map((v, i) => v * 0.6 + col.ink[i] * 0.12)); this.#draw(this.notes); gl.enable(gl.CULL_FACE); for (const m of [this.notes, this.keys]) { gl.cullFace(gl.FRONT); this.#use(this.boxes, 1, col.ink); this.#draw(m); gl.cullFace(gl.BACK); this.#use(this.boxes); this.#draw(m); } gl.disable(gl.CULL_FACE);
    if (wave.length) { gl.bindVertexArray(this.line.vao); gl.bindBuffer(gl.ARRAY_BUFFER, this.line.b); gl.bufferData(gl.ARRAY_BUFFER, wave, gl.DYNAMIC_DRAW); this.#use(this.raw); gl.drawArrays(gl.TRIANGLES, 0, wave.length / 6); }
  }
}
