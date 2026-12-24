import type { Family } from '../../page/shared/languages.ts'

export type Token = { kind: 'plain' | 'note' | 'text' | 'number' | 'word'; text: string }

const WORDS = {
  curly: 'as async await break case catch class const continue default do else enum export extends extern false final finally fn for foreach from func function go if impl implements import in instanceof interface let loop match mod module move mut namespace new nil null override package private protected pub public ref return self static struct super switch this throw trait true try type typeof undefined use using var void where while yield',
  hash: 'and as assert async await break case class continue def del do done elif else end esac except export False false fi finally for from function global if import in is lambda local module None nonlocal not or pass raise require return self then True true try unless until while with yield',
  sql: 'add all alter and as asc between by case check constraint create default delete desc distinct drop else end exists false foreign from full group having if in index inner insert into is join key left like limit not null offset on or order outer primary references returning right select set table then true union unique update values view when where with',
}

const STRINGS = '"(?:\\\\.|[^"\\\\\\n])*"|\'(?:\\\\.|[^\'\\\\\\n])*\''
const NUMBERS = '\\b\\d[\\d_.]*(?:e[+-]?\\d+)?[a-z]{0,3}\\b'
const wordsOf = (family: keyof typeof WORDS): string => `\\b(?:${WORDS[family].replaceAll(' ', '|')})\\b`
const signs = (note: string, text: string, word: string, flags = 'g'): RegExp => new RegExp(`(?<note>${note})|(?<text>${text})|(?<number>${NUMBERS})|(?<word>${word})`, flags)

const SIGNS: Record<Family, RegExp> = {
  curly: signs('\\/\\/[^\\n]*|\\/\\*[\\s\\S]*?(?:\\*\\/|$)', `${STRINGS}|\`(?:\\\\.|[^\`\\\\])*\``, wordsOf('curly')),
  hash: signs('(?<=^|\\s)#[^\\n]*', `"""[\\s\\S]*?"""|${STRINGS}`, wordsOf('hash'), 'gm'),
  sql: signs('--[^\\n]*|\\/\\*[\\s\\S]*?(?:\\*\\/|$)', STRINGS, wordsOf('sql'), 'gi'),
  markup: signs('<!--[\\s\\S]*?(?:-->|$)', STRINGS, '<\\/?[A-Za-z][\\w:-]*|\\/?>'),
}

const kindOf = (groups: Record<string, string | undefined> = {}): Token['kind'] => (groups.note !== undefined ? 'note' : groups.text !== undefined ? 'text' : groups.number !== undefined ? 'number' : 'word')

export function tokensOf(code: string, family: Family | null): Token[] {
  if (family === null) return [{ kind: 'plain', text: code }]
  const tokens: Token[] = []
  let done = 0
  for (const found of code.matchAll(SIGNS[family])) {
    if (found.index > done) tokens.push({ kind: 'plain', text: code.slice(done, found.index) })
    tokens.push({ kind: kindOf(found.groups), text: found[0] })
    done = found.index + found[0].length
  }
  if (done < code.length) tokens.push({ kind: 'plain', text: code.slice(done) })
  return tokens
}
