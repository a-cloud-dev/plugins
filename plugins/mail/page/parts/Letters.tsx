import { Surface, useState, useT } from '@a-cloud/ui'
import type { LettersData } from '../../surface/list/types.ts'

export type LettersEvents = { onKey: (key: string) => void; on: Record<string, (data: string) => void> }

const LOWEST = 80
const HIGHEST = 4000
const LINE = 52
const START = 56

const guess = ({ top, closed, head }: LettersData) => (top ? START : 0) + closed.length * LINE + (head ? LOWEST : 0)

export function Letters({ data, on, onKey }: LettersEvents & { data: LettersData }) {
  const t = useT()
  const [height, setHeight] = useState(0)
  const heard = (type: string, sent: unknown) => {
    if (type === 'height') return setHeight(Number(sent))
    if (type === 'key') return onKey(String(sent))
    on[type]?.(String(sent))
  }
  return <Surface name="letters" label={data.head ? data.head.name : t('talk.messages')} data={data} height={Math.min(HIGHEST, Math.max(LOWEST, height || guess(data)))} onMessage={({ type, data: sent }) => heard(type, sent)} />
}
