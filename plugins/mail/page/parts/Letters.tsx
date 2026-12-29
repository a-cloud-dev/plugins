import { Surface, useT } from '@a-cloud/ui'
import type { LettersData } from '../../surface/list/types.ts'

export type LettersEvents = { onKey: (key: string) => void; on: Record<string, (data: string) => void> }

export function Letters({ data, on, onKey }: LettersEvents & { data: LettersData }) {
  const t = useT()
  const heard = (type: string, sent: unknown) => {
    if (type === 'key') return onKey(String(sent))
    on[type]?.(String(sent))
  }
  return <Surface name="letters" label={data.head ? data.head.name : t('talk.messages')} data={data} height="content" onMessage={({ type, data: sent }) => heard(type, sent)} />
}
