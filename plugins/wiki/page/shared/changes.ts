import type { DiffLine, LookChange } from './types.ts'

export type Change = { kind: 'same' | 'changed' | 'skipped'; before: string; after: string; looks: LookChange[] }

const joined = (line: DiffLine, without: string): string =>
  line.parts
    .filter((part) => part.kind !== without)
    .map((part) => part.text)
    .join('')

export function changes(lines: DiffLine[]): Change[] {
  return lines.map((line) => {
    const before = joined(line, 'added')
    const after = joined(line, 'removed')
    const skipped = line.parts.some((part) => part.kind === 'skipped')
    return { kind: skipped ? 'skipped' : before === after ? 'same' : 'changed', before, after, looks: line.looks }
  })
}
