const SIGNS: Readonly<Record<string, string>> = {
  none: 'M9 15 L23 5',
  morph: 'M8 10 a3 3 0 1 0 6 0 a3 3 0 1 0 -6 0 M19 7 h6 v6 h-6 Z',
  fade: 'M8 4 v12 M12 4 v12 M17 4 v12 M23 4 v12',
  push: 'M24 10 H9 M13 6 L9 10 L13 14',
  wipe: 'M16 3 v14 M20 10 h5 M23 8 L25 10 L23 12',
  split: 'M13 3 v14 M19 3 v14 M10 10 H6 M22 10 h4',
  reveal: 'M12 3 v14 M16 10 h9 M22 7 L25 10 L22 13',
  cut: 'M9 5 L23 15 M9 15 L23 5',
  randomBar: 'M8 3 v14 M11 3 v14 M17 3 v14 M19 3 v14 M25 3 v14',
  shape: 'M10 10 a6 6 0 1 0 12 0 a6 6 0 1 0 -12 0',
  uncover: 'M14 3 h12 v14 h-12 Z M10 10 H5',
  cover: 'M6 3 h12 v14 h-12 Z M27 10 h-5',
  flash: 'M17 3 L11 11 h5 L14 17 L21 9 h-5 Z',
  dissolve: 'M8 6 h2 M13 5 h2 M19 6 h2 M24 5 h1 M10 10 h2 M16 10 h2 M22 11 h2 M8 14 h2 M14 15 h2 M20 14 h2',
  checker: 'M7 3 h6 v5 h-6 Z M19 3 h6 v5 h-6 Z M13 8 h6 v5 h-6 Z M7 13 h6 v4 h-6 Z M19 13 h6 v4 h-6 Z',
  blinds: 'M6 5 h20 M6 8 h20 M6 11 h20 M6 14 h20',
  clock: 'M16 10 V3 M16 10 L22 13 M10 10 a6 6 0 1 0 12 0 a6 6 0 1 0 -12 0',
  zoom: 'M12 7 h8 v6 h-8 Z M9 5 L6 3 M23 5 L26 3 M9 15 L6 17 M23 15 L26 17',
  random: 'M12 7 a4 4 0 1 1 5 4 v2 M17 16 v1',
  cube: 'M10 6 L18 4 L24 7 V15 L16 17 L10 14 Z M10 6 L16 9 L24 7 M16 9 V17',
  doors: 'M8 3 L14 6 V14 L8 17 Z M24 3 L18 6 V14 L24 17 Z',
  curtains: 'M7 3 h18 M7 3 q2 7 0 14 M12 3 q-1 7 -5 12 M25 3 q-2 7 0 14 M20 3 q1 7 5 12',
  pageCurlDouble: 'M7 4 h18 v8 l-5 5 h-13 Z M20 17 v-5 h5',
  ripple: 'M14 10 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 M10 10 a6 6 0 1 0 12 0 a6 6 0 1 0 -12 0',
  honeycomb: 'M12 5 l3 2 v4 l-3 2 l-3 -2 v-4 Z M19 7 l3 2 v4 l-3 2 l-3 -2',
  flip: 'M16 3 v14 M12 6 L7 4 V16 L12 14 Z M20 6 L25 4 V16 L20 14 Z',
  rotate: 'M22 10 a6 6 0 1 1 -2 -4 M20 3 v3 h-3',
  window: 'M7 4 h18 v12 h-18 Z M16 4 v12 M7 10 h18',
  comb: 'M7 4 h12 M13 8 h12 M7 12 h12 M13 16 h12',
}
const REST = 'M7 4 h9 v12 h-9 Z M20 10 h6 M23 7 L26 10 L23 13'

export const Motion = ({ name }: { name: string }) => (
  <svg width={32} height={20} viewBox="0 0 32 20" aria-hidden>
    <path d={SIGNS[name] ?? REST} fill="none" stroke="currentColor" strokeWidth={1.3} strokeLinecap="round" strokeLinejoin="round" />
  </svg>
)
