import { GROUPS } from '../editor/symbols.ts'

const SAFE: Record<string, string> = { '\\': '\\textbackslash{}', '~': '\\textasciitilde{}', '^': '\\textasciicircum{}', '<': '\\textless{}', '>': '\\textgreater{}', '|': '\\textbar{}', '\u00a0': '~', '\u2011': '-', '\u202f': '\\,', '\u2009': '\\,', '\u2212': '$-$', '\u2022': '\\textbullet{}', '\u2026': '\\ldots{}', '\u00ad': '\\-', '\u2610': '$\\square$', '\u2611': '$\\boxtimes$', '\u2612': '$\\boxtimes$', '\u2713': '$\\checkmark$' }
const MATHS = new Map(GROUPS.flatMap(({ symbols }) => symbols.map(({ sign, command }) => [sign, command] as const)).filter(([sign, command]) => !(sign in SAFE) && !command.includes('sqrt') && /[^\u0000-\u00ff]/.test(sign)))
const NOTHING = /[\u200b-\u200f\u2060\ufeff\u0000-\u0008\u000b\u000c\u000e-\u001f\ue000\ue001]/g
const ODD = /[\\~^<>|&%$#_{}\u00a0\u00ad]|[^\u0000-\u00ff]/gu

export const written = (words: string): string =>
  words
    .replace(NOTHING, '')
    .replace(/[ \t\r\n]+/g, ' ')
    .replace(ODD, (sign) => {
      const math = MATHS.get(sign)
      return SAFE[sign] ?? (math ? `$${math}$` : /[&%$#_{}]/.test(sign) ? `\\${sign}` : sign)
    })
