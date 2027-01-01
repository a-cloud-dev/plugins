import { DateField, FileField, IconButton, Image, Row, Section, Stack, Text, TextField, TimeField, useFormat, useT } from '@a-cloud/ui'
import type { Item, Kind } from '../shared/types.ts'
import { ChoiceList, DropDown, Grid, Scale, type AskProps } from './Choices.tsx'
import { NOWHERE, type Value } from './value.ts'

type Props = Omit<AskProps, 'label' | 'value'> & { value: Value | undefined; wrong: string | undefined; say: (text: string) => string }

const MOST_IN_LINE = 500
const LABELLED = new Set<Kind>(['short', 'long', 'number', 'drop', 'date', 'time'])
const SAYS_ITSELF = new Set<Kind>(['short', 'long', 'number', 'date', 'time', 'file'])

function Stars({ item, value, onChange }: AskProps) {
  const { fill } = useFormat()
  const steps = Array.from({ length: item.high }, (_, at) => at + 1)
  return (
    <Row gap={1} wrap>
      {steps.map((step) => (
        <IconButton key={step} icon="star" label={fill('ask.stars', { n: step, most: item.high })} pressed={step <= (value.number ?? 0)} onPress={() => onChange(value.number === step ? {} : { number: step })} />
      ))}
    </Row>
  )
}

function Address({ value, onChange }: AskProps) {
  const t = useT()
  const place = value.place ?? NOWHERE
  const set = (part: Partial<typeof place>) => onChange({ place: { ...place, ...part } })
  return (
    <Stack gap={2}>
      <TextField label={t('ask.street')} value={place.street} maxLength={200} onChange={(street) => set({ street })} />
      <TextField label={t('ask.postcode')} value={place.postcode} maxLength={20} onChange={(postcode) => set({ postcode })} />
      <TextField label={t('ask.city')} value={place.city} maxLength={200} onChange={(city) => set({ city })} />
      <TextField label={t('ask.country')} value={place.country} maxLength={200} onChange={(country) => set({ country })} />
    </Stack>
  )
}

function Field({ wrong, ...props }: AskProps & { wrong: string | undefined }) {
  const t = useT()
  const { item, label, value, onChange } = props
  const error = wrong === undefined ? {} : { error: wrong }
  const text = value.text ?? ''
  const setText = (next: string) => onChange(next === '' ? {} : { text: next })
  switch (item.kind) {
    case 'one':
    case 'many':
      return <ChoiceList {...props} />
    case 'drop':
      return <DropDown {...props} />
    case 'scale':
      return <Scale {...props} />
    case 'stars':
      return <Stars {...props} />
    case 'grid':
      return <Grid {...props} />
    case 'address':
      return <Address {...props} />
    case 'date':
      return <DateField label={label} value={text} {...error} onChange={setText} />
    case 'time':
      return <TimeField label={label} value={text} {...error} onChange={setText} />
    case 'file':
      return <FileField label={t('ask.files')} multiple {...error} onChange={(files) => onChange({ files })} />
    default:
      return <TextField label={label} value={text} {...error} multiline={item.kind === 'long'} maxLength={item.kind === 'long' ? 10_000 : MOST_IN_LINE} onChange={setText} />
  }
}

function Told({ item, say }: { item: Item; say: Props['say'] }) {
  const body = say(item.hint)
  return (
    <Stack gap={2}>
      {item.title === '' ? null : <Text size="large">{say(item.title)}</Text>}
      {item.picture === null ? null : <Image file={`picture-${item.picture}`} alt={say(item.title)} />}
      {body === '' ? null : <Text>{body}</Text>}
    </Stack>
  )
}

export function Question({ item, value = {}, wrong, say, ...rest }: Props) {
  const t = useT()
  if (item.kind === 'text' || item.kind === 'picture') return <Told item={item} say={say} />
  const title = say(item.title) || t('ask.untitled')
  const label = item.needed ? `${title} *` : title
  const hint = say(item.hint)
  const isLabelled = LABELLED.has(item.kind)
  const field = (
    <Stack gap={2}>
      {isLabelled ? <Field item={item} label={label} value={value} wrong={wrong} {...rest} /> : null}
      {hint === '' ? null : <Text tone="muted">{hint}</Text>}
      {item.picture === null ? null : <Image file={`picture-${item.picture}`} alt={title} />}
      {isLabelled ? null : <Field item={item} label={title} value={value} wrong={wrong} {...rest} />}
      {wrong === undefined || SAYS_ITSELF.has(item.kind) ? null : <Text tone="danger">{wrong}</Text>}
    </Stack>
  )
  return isLabelled ? field : <Section title={label}>{field}</Section>
}
