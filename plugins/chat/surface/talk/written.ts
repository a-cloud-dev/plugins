import { isWord, type Style } from './markup.ts'

export type Run = { text: string; styles: readonly Style[] }
export type Row = { kind: 'plain' | 'quote' | 'bullet' | 'number' | 'code'; runs: Run[]; number: number }

const SIGNS: [Style, string][] = [['bold', '*'], ['italic', '_'], ['strike', '~'], ['code', '`']]
const JOINT = '\u200b'

const textOf = (runs: readonly Run[]): string => runs.map((run) => run.text).join('')

function around(inner: string, sign: string, before: string, after: string): string {
  const [, lead = '', body = '', trail = ''] = /^(\s*)([\s\S]*?)(\s*)$/.exec(inner) ?? []
  if (body === '') return inner
  const start = lead === '' && isWord(before) ? JOINT : lead
  const end = trail === '' && isWord(after) ? JOINT : trail
  return start + sign + body + sign + end
}

function grouped(runs: readonly Run[], style: Style): { isOn: boolean; runs: Run[] }[] {
  const groups: { isOn: boolean; runs: Run[] }[] = []
  for (const run of runs.filter((one) => one.text !== '')) {
    const isOn = run.styles.includes(style)
    const last = groups.at(-1)
    if (last?.isOn === isOn) last.runs.push(run)
    else groups.push({ isOn, runs: [run] })
  }
  return groups
}

function signed(runs: readonly Run[], left: readonly [Style, string][], before: string, after: string): string {
  const [first, ...rest] = left
  if (!first) return textOf(runs)
  const [style, sign] = first
  let out = ''
  const groups = grouped(runs, style)
  for (const [at, group] of groups.entries()) {
    const earlier = out.at(-1) ?? before
    const later = textOf(groups[at + 1]?.runs ?? [])[0] ?? after
    out += group.isOn ? around(signed(group.runs, rest, sign, sign), sign, earlier, later) : signed(group.runs, rest, earlier, later)
  }
  return out
}

const startOf = (row: Row): string => ({ plain: '', code: '', quote: '> ', bullet: '- ', number: `${row.number}. ` })[row.kind]

export const plainRows = (rows: readonly Row[]): string => rows.map((row) => textOf(row.runs)).join('\n')

export function written(rows: readonly Row[]): string {
  if (plainRows(rows).trim() === '') return ''
  const lines = rows.flatMap((row, at) => {
    if (row.kind !== 'code') return [startOf(row) + signed(row.runs, SIGNS, '', '')]
    const line = textOf(row.runs)
    return [...(rows[at - 1]?.kind === 'code' ? [] : ['```']), line, ...(rows[at + 1]?.kind === 'code' ? [] : ['```'])]
  })
  return lines.join('\n')
}
