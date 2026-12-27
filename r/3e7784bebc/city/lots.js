// 마천루의 땅. 다섯 채는 저마다 길로 둘러싸인 제 블록 위에, 길과 나란히 선다. 자리는 격자의 칸 수로 적는다(왼쪽 아래 칸, 한 변의 칸 수).
import { TURN, PX, PZ } from './look.js';
const cs = Math.cos(TURN), sn = Math.sin(TURN);
export const RING = 3.9;   // 둘레 길의 반너비
const SET = { wide: { n: 6, at: [[-15, -25], [-9, -28], [-3, -26], [3, -28], [9, -25]] }, tall: { n: 3, at: [[-6, -25], [-4, -28], [-2, -23], [1, -28], [3, -25]] } };
/** 격자 자리 → 세상 자리 */
export const world = (x, z) => [cs * x - sn * z, sn * x + cs * z];
/** 다섯 블록: 칸 i j n, 격자 위의 가운데 x z와 반너비 hx hz */
export const lots = (tall) => { const { n, at } = SET[tall ? 'tall' : 'wide']; return at.map(([i, j]) => ({ i, j, n, x: (i + n / 2) * PX, z: (j + n / 2) * PZ, hx: (n * PX) / 2, hz: (n * PZ) / 2 })); };
/** 탑으로 곧장 이어지는 가로수 길: 블록 앞 한가운데 칸을 비워 카메라 쪽으로 뻗는다 */
export const mall = (tall, t) => { const L = lots(tall), a = L[t], w = a.n % 2 ? 1 : 2, i = a.i + ((a.n - w) >> 1); let m = 0; const hit = (j) => L.some((b) => i + w > b.i && i < b.i + b.n && j >= b.j && j < b.j + b.n); while (m < (tall ? 6 : 9) && !hit(a.j + a.n + m)) m++; return { i, j: a.j + a.n, n: w, m, x: (i + w / 2) * PX, z: (a.j + a.n + m / 2) * PZ, hx: (w * PX) / 2, hz: (m * PZ) / 2 }; };
/** 상자(x z 반너비)가 블록과 닿는가 */
export const over = (b, x, z, rx, rz, pad = 0) => Math.abs(x - b.x) < b.hx + rx + pad && Math.abs(z - b.z) < b.hz + rz + pad;
/** 탑이 설 방향: 길과 나란하고, 네 방향 가운데 창가를 가장 많이 보는 쪽 */
export const facing = (look) => { let best = 0, d = 9; for (let q = -2; q < 3; q++) { const a = -TURN + (q * Math.PI) / 2, e = Math.abs(Math.atan2(Math.sin(a - look), Math.cos(a - look))); if (e < d) { d = e; best = a; } } return best; };
