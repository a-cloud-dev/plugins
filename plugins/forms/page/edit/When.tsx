import { MultiSelectField, Select, Stack, useT } from '@a-cloud/ui'
import { OTHER } from '../ask/value.ts'
import { hasOptions, type Item } from '../shared/types.ts'
import type { PartProps } from './Checks.tsx'

const canDecide = ({ kind }: Item): boolean => hasOptions(kind) || kind === 'scale' || kind === 'stars'

export const decidersOf = (items: Item[], item: Item): Item[] => items.slice(0, items.findIndex(({ id }) => id === item.id)).filter(canDecide)

export function ShownWhen({ item, before, onChange }: PartProps & { before: Item[] }) {
  const t = useT()
  const { when } = item
  const decider = before.find(({ id }) => id === when.item)
  const steps = decider && !hasOptions(decider.kind) ? Array.from({ length: decider.high - (decider.kind === 'stars' ? 1 : decider.low) + 1 }, (_, at) => String(at + (decider.kind === 'stars' ? 1 : decider.low))) : []
  const answers = decider
    ? [...steps.map((value) => ({ value, label: value })), ...(hasOptions(decider.kind) ? decider.options.map(({ id, text }) => ({ value: id, label: text || t('ask.unnamed') })) : []), ...(decider.other ? [{ value: OTHER, label: t('ask.other') }] : [])]
    : []
  return (
    <Stack gap={2}>
      <Select
        label={t('when')}
        value={decider ? when.item : ''}
        options={[{ value: '', label: t('when.always') }, ...before.map(({ id, title }) => ({ value: id, label: title || t('ask.untitled') }))]}
        onChange={(chosen) => onChange({ when: { item: chosen, any: [] } })}
      />
      {decider ? <MultiSelectField label={t('when.any')} values={when.any.filter((value) => answers.some((answer) => answer.value === value))} options={answers} onChange={(any) => onChange({ when: { ...when, any } })} /> : null}
    </Stack>
  )
}
