import type { Text } from '@codemirror/state'
import katex from 'katex'
import { pairsIn } from '../editor/ahead.ts'

const DEFINED = /\\(?:(?:re|provide)?newcommand|DeclareMathOperator)(\*?)\s*\{?\\([A-Za-z@]+)\}?(?:\[\d\])?(?:\[[^\]]{0,500}\])?\s*\{/g
const LIKE: Record<string, string> = { eqnarray: 'align', multline: 'gather', flalign: 'align' }
const LARGEST = 40
const MOST_STEPS = 2000

export type Macros = Record<string, string>

const held = new WeakMap<Text, Macros>()

export function macrosOf(doc: Text): Macros {
  const known = held.get(doc)
  if (known) return known
  const macros: Macros = {}
  const source = doc.toString()
  const all = [...source.matchAll(DEFINED)]
  const pairs = all.length > 0 ? pairsIn(source) : new Map<number, number>()
  for (const found of all) {
    const from = found.index + found[0].length
    const end = pairs.get(from - 1)
    if (end === undefined) continue
    const body = source.slice(from, end)
    macros[`\\${found[2] ?? ''}`] = found[0].includes('Operator') ? `\\operatorname${found[1] ?? ''}{${body}}` : body
  }
  held.set(doc, macros)
  return macros
}

export function put(dom: HTMLElement, body: string, isBlock: boolean, macros: Macros): boolean {
  const plain = body
    .replace(/\\label\{[^}]{0,500}\}/g, '')
    .replace(/\\(begin|end)\{(?:displaymath|math)\}/g, '')
    .replace(/\\(begin|end)\{(eqnarray|multline|flalign)(\*?)\}/g, (_, way: string, name: string, star: string) => `\\${way}{${LIKE[name] ?? name}${star}}`)
    .trim()
  if (plain === '') return false
  try {
    katex.render(plain, dom, { displayMode: isBlock, macros: { ...macros }, throwOnError: true, strict: 'ignore', trust: false, maxSize: LARGEST, maxExpand: MOST_STEPS })
    return true
  } catch {
    dom.replaceChildren()
    return false
  }
}

let isDressed = false

export function dress(assets: string): void {
  if (isDressed) return
  isDressed = true
  const link = document.createElement('link')
  link.rel = 'stylesheet'
  link.href = new URL('katex/katex.css', assets).href
  document.head.append(link)
}
