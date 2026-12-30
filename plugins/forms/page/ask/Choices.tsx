import { List, ListItem, Row, Select, Stack, Text, TextField, ToggleChip, useT } from '@a-cloud/ui'
import type { Choice, Item } from '../shared/types.ts'
import { optionsOf } from './mix.ts'
import { OTHER, type Value } from './value.ts'

export type AskProps = { item: Item; label: string; value: Value; mixing: number; full: string[]; onChange: (value: Value) => void }

const isFullIn = ({ item, full }: Pick<AskProps, 'item' | 'full'>) => ({ id }: Choice): boolean => full.includes(`${item.id}.${id}`)

export function ChoiceList({ item, label, value, mixing, full, onChange }: AskProps) {
  const t = useT()
  const isFull = isFullIn({ item, full })
  const picks = value.picks ?? []
  const isSeveral = item.kind === 'many'
  const isOther = typeof value.other === 'string'
  const pick = (id: string, isOn: boolean) => {
    if (isSeveral) onChange({ ...value, picks: isOn ? [...picks, id] : picks.filter((one) => one !== id) })
    else onChange(isOn ? { picks: [id] } : {})
  }
  const other = (words: string | null) => onChange({ ...(isSeveral ? value : {}), other: words })
  return (
    <List label={label}>
      {optionsOf(item, mixing).map((option) => {
        const isOn = picks.includes(option.id)
        if (isFull(option) && !isOn) return <ListItem key={option.id} title={option.text || t('ask.unnamed')} description={t('ask.full')} struck wrap />
        return <ListItem key={option.id} title={option.text || t('ask.unnamed')} wrap checked={isOn} onCheck={(next) => pick(option.id, next)} onPress={() => pick(option.id, !isOn)} />
      })}
      {item.other ? (
        <ListItem
          key={OTHER}
          title={t('ask.other')}
          checked={isOther}
          onCheck={(next) => other(next ? '' : null)}
          onPress={() => other(isOther ? null : '')}
          below={isOther ? <TextField label={t('ask.other.words')} value={value.other ?? ''} maxLength={200} autoFocus onChange={other} /> : undefined}
        />
      ) : null}
    </List>
  )
}

export function DropDown({ item, label, value, mixing, full, onChange }: AskProps) {
  const t = useT()
  const isFull = isFullIn({ item, full })
  const isOther = typeof value.other === 'string'
  const chosen = isOther ? OTHER : (value.picks?.[0] ?? '')
  const offered = optionsOf(item, mixing).filter((option) => !isFull(option) || option.id === chosen)
  const options = [
    { value: '', label: t('ask.choose') },
    ...offered.map((option) => ({ value: option.id, label: option.text || t('ask.unnamed') })),
    ...(item.other ? [{ value: OTHER, label: t('ask.other') }] : []),
  ]
  const choose = (id: string) => onChange(id === '' ? {} : id === OTHER ? { other: '' } : { picks: [id] })
  return (
    <Stack gap={2}>
      <Select label={label} value={chosen} options={options} search={options.length > 12} onChange={choose} />
      {isOther ? <TextField label={t('ask.other.words')} value={value.other ?? ''} maxLength={200} onChange={(other) => onChange({ other })} /> : null}
    </Stack>
  )
}

export function Scale({ item, value, onChange }: AskProps) {
  const steps = Array.from({ length: item.high - item.low + 1 }, (_, at) => item.low + at)
  const ends = [item.low_words && `${item.low} = ${item.low_words}`, item.high_words && `${item.high} = ${item.high_words}`].filter(Boolean)
  return (
    <Stack gap={2}>
      {ends.length === 0 ? null : <Text tone="muted">{ends.join(' · ')}</Text>}
      <Row gap={2} wrap>
        {steps.map((step) => (
          <ToggleChip key={step} label={String(step)} pressed={value.number === step} onChange={(isOn) => onChange(isOn ? { number: step } : {})} />
        ))}
      </Row>
    </Stack>
  )
}

export function Grid({ item, value, onChange }: AskProps) {
  const t = useT()
  const lines = value.lines ?? {}
  const pick = (row: string, column: string, isOn: boolean) => {
    const held = lines[row] ?? []
    const next = isOn ? (item.many ? [...held, column] : [column]) : held.filter((one) => one !== column)
    onChange({ lines: { ...lines, [row]: next } })
  }
  return (
    <Stack gap={3}>
      {item.rows.map((row) => (
        <Stack key={row.id} gap={1}>
          <Text>{row.text || t('ask.unnamed')}</Text>
          <Row gap={2} wrap>
            {item.options.map((column) => (
              <ToggleChip key={column.id} label={column.text || t('ask.unnamed')} pressed={(lines[row.id] ?? []).includes(column.id)} onChange={(isOn) => pick(row.id, column.id, isOn)} />
            ))}
          </Row>
        </Stack>
      ))}
    </Stack>
  )
}
