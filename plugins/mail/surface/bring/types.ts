export type Held = { id: number; name: string; size: number; before: number; state: string }
export type BringData = { words: { choose: string; drop: string; large: string; failed: string }; imports: Held[] }
export type Sent = { import: number | null; name: string; size: number; start: number; last: boolean; file: string }
