export type Span = { text: string; bold?: boolean; italic?: boolean; underline?: boolean; strike?: boolean; code?: boolean; link?: string; color?: string; background?: string; bare?: boolean; size?: number }
export type Size = { value: number; percent: boolean }
export type Cell = { blocks: Block[]; header?: boolean; colspan?: number; rowspan?: number; background?: string; width?: Size; padding?: number[] }
export type Grid = { rows: Cell[][]; layout?: boolean; border?: boolean; width?: Size; background?: string }
export type Shown = { local?: number; alt?: string; width?: number; height?: number; link?: string }
export type Block = { kind: string; level?: number; quote?: number; align?: 'center' | 'right'; rtl?: boolean; marker?: string; spans?: Span[]; image?: Shown; table?: Grid }
export type MailData = { blocks: Block[]; pictures: Record<string, string>; quoted: string; marked: string[] }
