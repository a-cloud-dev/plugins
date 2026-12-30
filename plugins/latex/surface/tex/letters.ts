import type { Trouble } from './log.ts'
import type { Source } from './typesetter.ts'

export const OLD_LETTERS = 'Old letters with XeLaTeX'

const LOADED = /font information for T1\+/
const ASKED = /^[^%]*\\usepackage\s*\[[^\]]*\bT1\b[^\]]*\]\s*\{[^}]*\bfontenc\b/
const OTHER = /[ßÿ×÷\u0100-\uffff]/

export function oldLetters(sources: readonly Source[], log: string): Trouble[] {
  if (!LOADED.test(log)) return []
  const texts = sources.flatMap((source) => ('text' in source && /\.(tex|sty|cls|ltx)$/i.test(source.path) ? [source] : []))
  if (!texts.some(({ text }) => OTHER.test(text.toString()))) return []
  for (const { path, text } of texts) {
    let number = 0
    for (const line of text.iterLines()) {
      number += 1
      if (ASKED.test(line)) return [{ level: 'error', path, line: number, message: OLD_LETTERS, near: '' }]
    }
  }
  return []
}
