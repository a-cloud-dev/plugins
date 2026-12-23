import type { Style } from '../types.ts'

export const PER_POINT = 4 / 3

const NARROW = '"Office Narrow", Carlito, "Segoe UI", sans-serif'
const INSTEAD: Record<string, string> = {
  calibri: NARROW,
  'calibri light': NARROW,
  aptos: `Inter, ${NARROW}`,
  'aptos narrow': NARROW,
  arial: '"Liberation Sans", Helvetica, sans-serif',
  helvetica: '"Liberation Sans", Arial, sans-serif',
  'times new roman': '"Liberation Serif", Tinos, serif',
  cambria: 'Caladea, "Liberation Serif", serif',
  georgia: 'Gelasio, "Liberation Serif", serif',
  'courier new': '"Liberation Mono", monospace',
  consolas: '"Liberation Mono", monospace',
}

export const family = (name: string): string => `"${name.replaceAll('"', '')}", ${INSTEAD[name.toLowerCase()] ?? 'Inter, system-ui, sans-serif'}`

export function fontOf(style: Pick<Style, 'font' | 'size' | 'bold' | 'italic' | 'vert'>, scale: number): string {
  const small = style.vert === 'Baseline' ? 1 : 0.66
  return `${style.italic ? 'italic ' : ''}${style.bold ? '700 ' : ''}${(style.size * PER_POINT * scale * small).toFixed(2)}px ${family(style.font)}`
}

const FACES: readonly (readonly [string, FontFaceDescriptors])[] = [
  ['narrow.woff2', {}],
  ['narrow-bold.woff2', { weight: '700' }],
  ['narrow-italic.woff2', { style: 'italic' }],
  ['narrow-bold-italic.woff2', { weight: '700', style: 'italic' }],
]

let loading: Promise<unknown> | null = null

export function loadFonts(assets: string): Promise<unknown> {
  loading ??= Promise.all(
    FACES.map(async ([file, face]) => {
      const font = new FontFace('Office Narrow', `url(${new URL(file, assets).href})`, face)
      document.fonts.add(await font.load())
    }),
  ).catch(() => undefined)
  return loading
}

const widths = new Map<string, number>()

export function widthOf(pen: CanvasRenderingContext2D, font: string, text: string): number {
  const key = `${font}|${text}`
  const known = widths.get(key)
  if (known !== undefined) return known
  if (widths.size > 40_000) widths.clear()
  pen.font = font
  const { width } = pen.measureText(text)
  widths.set(key, width)
  return width
}

export const forgetWidths = (): void => widths.clear()
