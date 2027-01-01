import type { Thing } from './thing.ts'

export type Measure = (text: string, size: number, isMono: boolean) => number
export type Laid = { readonly lines: readonly string[]; readonly size: number; readonly width: number }

export const LINE = 1.25
export const PADDING = 10
const SMALLEST = 8
const LARGEST = 56
const MONO = [3, 8]

export const isMono = ({ more }: Thing): boolean => typeof more.fontFamily === 'number' && MONO.includes(more.fontFamily)

function broken(word: string, width: number, fits: (text: string) => boolean): string[] {
  const lines: string[] = []
  let line = ''
  for (const letter of word) {
    if (line !== '' && !fits(line + letter)) {
      lines.push(line)
      line = letter
    } else line += letter
  }
  return width > 0 ? [...lines, line] : [word]
}

export function wrapped(text: string, width: number, measure: (text: string) => number): string[] {
  const fits = (line: string): boolean => measure(line) <= width
  return text.split('\n').flatMap((passage) => {
    const lines: string[] = []
    let line = ''
    for (const word of passage.split(/(?<=\s)/)) {
      if (fits((line + word).trimEnd())) line += word
      else {
        if (line !== '') lines.push(line.trimEnd())
        const parts = fits(word.trimEnd()) ? [word] : broken(word, width, fits)
        lines.push(...parts.slice(0, -1))
        line = parts.at(-1) ?? ''
      }
    }
    return [...lines, line.trimEnd()]
  })
}

export function room(thing: Thing): { readonly w: number; readonly h: number } {
  const part = thing.kind !== 'shape' ? 1 : { rect: 1, round: 1, oval: 0.72, diamond: 0.5, triangle: 0.5, hexagon: 0.75, slant: 0.7, star: 0.45 }[thing.form]
  return { w: Math.max(1, thing.w * part - PADDING * 2), h: Math.max(1, thing.h * part - PADDING * 2) }
}

function at(thing: Thing, size: number, width: number, measure: Measure): Laid {
  const mono = isMono(thing)
  const said = (line: string): number => measure(line, size, mono)
  const lines = wrapped(thing.text, width, said)
  return { lines, size, width: Math.max(0, ...lines.map(said)) }
}

export function laid(thing: Thing, measure: Measure): Laid {
  if (thing.kind === 'text') return at(thing, thing.size, thing.fixed ? thing.w : Infinity, measure)
  const { w, h } = room(thing)
  if (thing.kind !== 'note' || thing.size > 0) return at(thing, thing.size || 20, w, measure)
  let [low, high] = [SMALLEST, LARGEST]
  while (low < high) {
    const size = Math.ceil((low + high) / 2)
    const longest = Math.max(0, ...thing.text.split(/\s+/).map((word) => measure(word, size, false)))
    const isFitting = longest <= w && at(thing, size, w, measure).lines.length * size * LINE <= h
    if (isFitting) low = size
    else high = size - 1
  }
  return at(thing, low, w, measure)
}

export function grownBy(thing: Thing, measure: Measure): Pick<Thing, 'w' | 'h'> {
  const { lines, size, width } = laid(thing, measure)
  const height = Math.ceil(lines.length * size * LINE)
  if (thing.kind === 'text') return { w: thing.fixed ? thing.w : Math.ceil(width) + 1, h: height }
  return { w: thing.w, h: thing.kind === 'shape' ? Math.max(thing.h, height + PADDING * 2) : thing.h }
}
