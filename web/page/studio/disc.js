// 원반을 그리는 붓. 음악을 모른다. 상자(각, 반지름, 높이)와 띠를 받아 한 번에 그린다. 외부 라이브러리 없음.
//
// 자리는 (각, 높이, 반지름)이다. 각 0이 보는 사람 쪽이고, 커지면 오른쪽으로 돈다.
const WAVE = `
uniform vec2 K[6];
float swell(float r){ float y=0.; for(int i=0;i<6;i++){ float d=(r-K[i].x*11.)/.8; y+=K[i].y*exp(-K[i].x*2.6)*exp(-d*d)*.3; } return r>5.7?0.:y; }`;
const HEAD = `#version 300 es
precision highp float; precision highp int;`;
const BOX_V = `${HEAD}
layout(location=0) in vec3 p; layout(location=1) in vec3 n; layout(location=2) in vec4 A; layout(location=3) in vec4 B; layout(location=4) in vec3 C;
uniform mat4 M; uniform vec2 off; uniform int pass; out vec3 col; ${WAVE}
void main(){
  float o=pass==1?.034:0.; float r0=A.z-o, r1=A.w+o, mid=(A.z+A.w)*.5;
  float a=mix(A.x-o/max(mid,.4),A.y+o/max(mid,.4),p.x), r=mix(r0,r1,p.z), y=mix(B.x-(pass==1?.0:0.),B.y+o,p.y)+swell(mid);
  vec3 w=vec3(r*sin(a),y,r*cos(a));
  if(pass==2){ float h=y-swell(mid); w.x+=h*.42; w.z-=h*.5; w.y=.012+swell(length(w.xz)); }
  vec3 N=normalize(vec3(n.x*cos(a)+n.z*sin(a),n.y,-n.x*sin(a)+n.z*cos(a)));
  float s=n.y>.5?1.:.60+.17*step(.0,dot(N,normalize(vec3(-.8,0.,.6))));
  col=C*mix(s,1.,B.z); gl_Position=M*vec4(w,1.); gl_Position.xy+=off*gl_Position.w;
}`;
const FLAT_F = `${HEAD}
in vec3 col; uniform vec3 tint; uniform int pass; out vec4 o; void main(){ o=vec4(pass>0?tint:col,1.); }`;
const RIB_V = `${HEAD}
layout(location=0) in vec3 p; layout(location=1) in vec3 c; uniform mat4 M; uniform vec2 off; uniform int pass; out vec3 col; ${WAVE}
void main(){ float r=p.z,y=p.y+swell(r); vec3 w=vec3(r*sin(p.x),y,r*cos(p.x)); if(pass==2){ w.x+=p.y*.42; w.z-=p.y*.5; w.y=.012+swell(length(w.xz)); } col=c; gl_Position=M*vec4(w,1.); gl_Position.xy+=off*gl_Position.w; }`;
const DISC_V = `${HEAD}
layout(location=0) in vec2 p; uniform mat4 M; uniform vec2 off; out vec2 q; ${WAVE}
void main(){ q=p; gl_Position=M*vec4(p.y*sin(p.x),swell(p.y),p.y*cos(p.x),1.); gl_Position.xy+=off*gl_Position.w; }`;
// 홈: 고리의 가장자리는 잉크 줄, 마디는 굵은 살, 박은 가는 살. 펼친 고리에는 음의 줄이 선다.
const DISC_F = `${HEAD}
in vec2 q; uniform vec3 disc, ink, bright; uniform float edge[6], turn[5], steps, beats, bars; uniform int hot, open; uniform float lanes; uniform float lit[5]; out vec4 o;
float line(float x,float w){ float f=fwidth(x); return 1.-smoothstep(w,w+1.5,abs(x)/max(f,1e-5)); }
float spoke(float a,float n,float w){ float x=a/6.2831853*n; x=x-floor(x+.5); float f=fwidth(a)/6.2831853*n; if(f>.3) return 0.; return 1.-smoothstep(w,w+1.5,abs(x)/max(f,1e-5)); }
void main(){
  float r=q.y; int k=-1; for(int i=0;i<5;i++) if(r>=edge[i]&&r<edge[i+1]) k=i;
  vec3 c=disc*(k<0?.86:(k%2==0?1.:.93));
  if(k>=0){
    float a=q.x-turn[k]; c=mix(c,bright,lit[k]*.16+(k==hot?.09:0.));
    float gap=(r-edge[k])/(edge[k+1]-edge[k]);
    c=mix(c,ink,.10*spoke(a,beats,.3)); c=mix(c,ink,.42*spoke(a,bars,.7));
    if(k==open){ c=mix(c,ink,.10*spoke(a,steps,.2)); float l=gap*lanes; c=mix(c,ink,.2*line(l-floor(l+.5),.9)); }
    else { float g=r*13.; c=mix(c,ink,.055*line(g-floor(g+.5),.2)); }
  }
  for(int i=0;i<6;i++) c=mix(c,ink,.75*line(r-edge[i],.8));
  o=vec4(c,1.);
}`;
const make = (gl, v, f) => {
  const p = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) { const h = gl.createShader(t); gl.shaderSource(h, s); gl.compileShader(h); if (!gl.getShaderParameter(h, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(h)); gl.attachShader(p, h); }
  gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
  const u = {}; for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(p, i).name.replace('[0]', ''); u[n] = gl.getUniformLocation(p, n); } return { p, u };
};
// 한 변이 1인 상자를 각을 따라 쪼갠다. 바닥은 안 보인다.
const box = (segs) => {
  const v = [], quad = (a, b, c, d, n) => { for (const x of [a, b, c, a, c, d]) v.push(...x, ...n); };
  for (let i = 0; i < segs; i++) { const x = i / segs, y = (i + 1) / segs; quad([x, 1, 1], [y, 1, 1], [y, 1, 0], [x, 1, 0], [0, 1, 0]); quad([x, 0, 1], [y, 0, 1], [y, 1, 1], [x, 1, 1], [0, 0, 1]); quad([y, 0, 0], [x, 0, 0], [x, 1, 0], [y, 1, 0], [0, 0, -1]); }
  quad([0, 0, 0], [0, 0, 1], [0, 1, 1], [0, 1, 0], [-1, 0, 0]); quad([1, 0, 1], [1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 0]); return new Float32Array(v);
};
export const RIM = 5.55;
export class Disc {
  constructor(canvas) {
    const gl = (this.gl = canvas.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'high-performance' })); if (!gl) throw new Error('This page needs WebGL 2');
    this.canvas = canvas; this.boxes = make(gl, BOX_V, FLAT_F); this.rib = make(gl, RIB_V, FLAT_F); this.disc = make(gl, DISC_V, DISC_F);
    this.fine = this.#mesh(box(12), 2600); this.coarse = this.#mesh(box(3), 2600);
    const d = [], R = 72, S = 160; for (let i = 0; i < R; i++) for (let j = 0; j < S; j++) { const [r, q] = [(i / R) * RIM, ((i + 1) / R) * RIM], [a, b] = [(j / S) * 2 * Math.PI, ((j + 1) / S) * 2 * Math.PI]; d.push(a, r, a, q, b, q, a, r, b, q, b, r); }
    this.dv = gl.createVertexArray(); gl.bindVertexArray(this.dv); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(d), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); this.dn = d.length / 2;
    this.rv = gl.createVertexArray(); gl.bindVertexArray(this.rv); this.rb = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, this.rb); for (const [i, o] of [[0, 0], [1, 12]]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 24, o); }
    gl.enable(gl.DEPTH_TEST); this.M = new Float32Array(16); this.off = [0, 0]; this.kicks = new Float32Array(12); this.view = { tilt: 0.9, px: 300, cx: 400, cy: 300 };
  }
  #mesh(v, most) {
    const gl = this.gl, vao = gl.createVertexArray(); gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, v, gl.STATIC_DRAW);
    for (const [i, o] of [[0, 0], [1, 12]]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 24, o); }
    const b = gl.createBuffer(), data = new Float32Array(most * 11); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data.byteLength, gl.DYNAMIC_DRAW);
    for (const [i, s, o] of [[2, 4, 0], [3, 4, 16], [4, 3, 32]]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, s, gl.FLOAT, false, 44, o); gl.vertexAttribDivisor(i, 1); }
    return { vao, b, data, n: 0, most, verts: v.length / 6, clear() { this.n = 0; }, add(a0, a1, r0, r1, y0, y1, c, flat = 0) { if (this.n >= most) return; const d = this.data; let k = this.n++ * 11; d[k++] = a0; d[k++] = a1; d[k++] = r0; d[k++] = r1; d[k++] = y0; d[k++] = y1; d[k++] = flat; d[k++] = 0; d[k++] = c[0]; d[k++] = c[1]; d[k] = c[2]; } };
  }
  size() { const c = this.canvas, d = Math.min(2, devicePixelRatio || 1), w = Math.round(c.clientWidth * d), h = Math.round(c.clientHeight * d); if (c.width !== w || c.height !== h) { c.width = w; c.height = h; } }
  /** tilt: 1.57이면 바로 위에서. px: 원반 반지름이 화면에서 몇 픽셀인가. cx, cy: 가운데가 놓일 자리(CSS 픽셀). */
  look({ tilt, px, cx, cy }) {
    this.view = { tilt, px, cx, cy }; const W = this.canvas.clientWidth, H = this.canvas.clientHeight, f = 1 / Math.tan(0.31), D = ((f * H) / 2) * (RIM / px), c = Math.cos(tilt), s = Math.sin(tilt), A = W / H, n = 1, z = 120;
    // 눈은 (0, D sin, D cos)에서 가운데를 본다. 오른쪽 x, 위 u=(0,c,-s), 뒤 b=(0,s,c)
    const V = [1, 0, 0, 0, c, s, 0, -s, c], P0 = f / A, P2 = (z + n) / (n - z), P3 = (2 * z * n) / (n - z), M = this.M; // V는 열 우선
    for (let i = 0; i < 3; i++) { const x = V[i * 3], y = V[i * 3 + 1], w = V[i * 3 + 2]; M[i * 4] = P0 * x; M[i * 4 + 1] = f * y; M[i * 4 + 2] = P2 * w; M[i * 4 + 3] = -w; }
    M[12] = 0; M[13] = 0; M[14] = P2 * -D + P3; M[15] = D; this.off = [(2 * cx) / W - 1, 1 - (2 * cy) / H]; this.eye = { D, c, s, f, A, W, H };
  }
  /** 화면의 점이 원반의 어디인가: {a, r}. 하늘이면 null. */
  spot(x, y) {
    const { D, c, s, f, A, W, H } = this.eye, X = ((2 * x) / W - 1 - this.off[0]) / (f / A), Y = (1 - (2 * y) / H - this.off[1]) / f, d = [X, Y * c - s, -Y * s - c], o = [0, D * s, D * c]; if (d[1] >= -1e-4) return null;
    const t = -o[1] / d[1], px = o[0] + d[0] * t, pz = o[2] + d[2] * t; return { a: Math.atan2(px, pz), r: Math.hypot(px, pz) };
  }
  /** 원반 위의 점이 화면의 어디인가(CSS 픽셀). */
  place(a, r, y = 0) { const M = this.M, p = [r * Math.sin(a), y, r * Math.cos(a)], g = (i) => M[i] * p[0] + M[4 + i] * p[1] + M[8 + i] * p[2] + M[12 + i], w = g(3); return [((g(0) / w + this.off[0] + 1) / 2) * this.eye.W, ((1 - g(1) / w - this.off[1]) / 2) * this.eye.H]; }
  #use(q, pass, tint) { const gl = this.gl; gl.useProgram(q.p); gl.uniformMatrix4fv(q.u.M, false, this.M); gl.uniform2fv(q.u.off, this.off); gl.uniform2fv(q.u.K, this.kicks); if (q.u.pass) gl.uniform1i(q.u.pass, pass); if (q.u.tint && tint) gl.uniform3fv(q.u.tint, tint); }
  #send(m) { const gl = this.gl; gl.bindBuffer(gl.ARRAY_BUFFER, m.b); gl.bufferSubData(gl.ARRAY_BUFFER, 0, m.data, 0, m.n * 11); }
  #draw(m, from = 0) { const gl = this.gl; if (m.n <= from) return; gl.bindVertexArray(m.vao); gl.drawArraysInstanced(gl.TRIANGLES, 0, m.verts, m.n); }
  draw(col, face, ribbon) {
    const gl = this.gl; this.size(); gl.viewport(0, 0, this.canvas.width, this.canvas.height); gl.clearColor(...col.bg, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); this.#send(this.fine); this.#send(this.coarse); gl.disable(gl.CULL_FACE);
    this.#use(this.boxes, 0); this.#draw(this.coarse);
    const d = this.disc; this.#use(d, 0); gl.uniform3fv(d.u.disc, col.disc); gl.uniform3fv(d.u.ink, col.ink); gl.uniform3fv(d.u.bright, col.text === undefined ? [1, 1, 1] : [1, 0.97, 0.9]); gl.uniform1fv(d.u.edge, face.edge); gl.uniform1fv(d.u.turn, face.turn); gl.uniform1fv(d.u.lit, face.lit); gl.uniform1f(d.u.steps, face.steps); gl.uniform1f(d.u.beats, face.steps / 4); gl.uniform1f(d.u.bars, face.steps / 16); gl.uniform1i(d.u.hot, face.hot); gl.uniform1i(d.u.open, face.open); gl.uniform1f(d.u.lanes, face.lanes);
    gl.bindVertexArray(this.dv); gl.drawArrays(gl.TRIANGLES, 0, this.dn);
    const shade = col.disc.map((v, i) => v * 0.62 + col.ink[i] * 0.12); this.#use(this.boxes, 2, shade); this.#draw(this.fine);
    if (ribbon.length) { gl.bindVertexArray(this.rv); gl.bindBuffer(gl.ARRAY_BUFFER, this.rb); gl.bufferData(gl.ARRAY_BUFFER, ribbon, gl.DYNAMIC_DRAW); this.#use(this.rib, 2, shade); gl.drawArrays(gl.TRIANGLES, 0, ribbon.length / 6); this.#use(this.rib, 0); gl.drawArrays(gl.TRIANGLES, 0, ribbon.length / 6); }
    // 잉크 테두리: 조금 부풀린 상자의 뒷면만.
    gl.enable(gl.CULL_FACE); gl.cullFace(gl.FRONT); this.#use(this.boxes, 1, col.ink); this.#draw(this.fine); gl.cullFace(gl.BACK); this.#use(this.boxes, 0); this.#draw(this.fine); gl.disable(gl.CULL_FACE);
  }
}
