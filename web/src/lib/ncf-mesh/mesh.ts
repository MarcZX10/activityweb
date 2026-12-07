export const COVERS = 3;

export function coverFor(id: string): 0 | 1 | 2 {
  let h = 0x811c9dc5;
  for (const b of new TextEncoder().encode(id)) {
    h ^= b;
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return (h % COVERS) as 0 | 1 | 2;
}

export function coverClass(id: string): string {
  return `mesh-cover mesh-cover-${coverFor(id)} grain`;
}

export const MOTION = {
  fast: 100,
  quick: 150,
  base: 200,
  slow: 300,
  hover: 150,
  press: 100,
  toastIn: 200,
  toastOut: 300,
  spin: 800,
  blink: 1100,
  easeOut: [0.16, 1, 0.3, 1] as const,
  easeIn: [0.7, 0, 0.84, 0] as const,
  easeOutCss: "cubic-bezier(0.16, 1, 0.3, 1)",
  easeInCss: "cubic-bezier(0.7, 0, 0.84, 0)",
} as const;

export function reducedMotion(): boolean {
  return typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}
