import { Stack, TextField, useLocale, useT } from '@a-cloud/ui'
import { numberOf } from '../ask/value.ts'
import { hasOptions } from '../shared/types.ts'
import type { PartProps } from './Checks.tsx'

const HAND_MARKED = new Set(['long', 'grid', 'address', 'file'])

export function QuizPart({ item, onChange }: PartProps) {
  const t = useT()
  const locale = useLocale()
  const isTyped = !hasOptions(item.kind) && !HAND_MARKED.has(item.kind)
  const linesOf = (text: string) => text.split('\n').slice(0, 20).map((line) => (item.kind === 'number' ? numberOf(line, locale) : line).slice(0, 200))
  return (
    <Stack gap={2}>
      <TextField label={t('quiz.points')} value={item.points === 0 ? '' : String(item.points)} maxLength={4} onChange={(text) => onChange({ points: Math.min(1000, Number(text.replace(/\D/g, ''))) }, 'points')} />
      {isTyped ? <TextField label={t('quiz.rights')} hint={t(`quiz.rights.${item.kind === 'date' ? 'day' : 'hint'}`)} multiline value={item.right.join('\n')} onChange={(text) => onChange({ right: text === '' ? [] : linesOf(text) }, 'right')} /> : null}
      {HAND_MARKED.has(item.kind) ? null : <TextField label={t('quiz.praise')} value={item.praise} maxLength={1000} onChange={(praise) => onChange({ praise }, 'praise')} />}
      <TextField label={t('quiz.correction')} value={item.correction} maxLength={1000} onChange={(correction) => onChange({ correction }, 'correction')} />
    </Stack>
  )
}
