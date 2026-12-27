// 음량계: 탑과 동네가 제 소리의 크기만큼 들썩인다. 빠르게 오르고(25ms) 천천히 내려온다(170ms).
/** 탑 키의 몇 할까지 늘어나는가: 보통 때와 드롭. 드론의 거리도 이만큼 더 잡는다. */
export const LIFT = 0.11, PEAK = 0.15;
/** 크기 → 0~1. 가장 컸던 때를 1로, 줄곧 깔린 소리는 바닥으로 보아 큰 소리와 작은 소리의 차이만 남긴다. */
export class Meter {
  top = 0; low = 0; e = 0;
  step(dt, v) {
    this.top = Math.max(this.top * Math.exp(-dt / 25), v, 0.02); this.low += (v - this.low) * Math.min(1, dt / (v < this.low ? 0.15 : 2.5)); const lo = Math.min(this.low, this.top * 0.6);
    const x = Math.max(0, Math.min(1, (v - lo) / (this.top - lo))); return (this.e += (x - this.e) * (1 - Math.exp(-dt / (x > this.e ? 0.025 : 0.17))));
  }
}
/** 덩이마다의 몫: 맨 아래(15)는 0, 위로 갈수록 크게. 평균이 1이다. */
export const SHARE = (() => { const a = Array.from({ length: 16 }, (_, k) => ((15 - k) / 15) ** 1.2), m = a.reduce((x, y) => x + y) / 16; return a.map((x) => x / m); })();
