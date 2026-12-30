import { DateField, Row, Select, Stack, Switch, TextField, TimeField, useLocale, useT } from '@a-cloud/ui'
import { numberOf } from '../ask/value.ts'
import { NO_CHECK, type Check, type Item } from '../shared/types.ts'

export type PartProps = { item: Item; onChange: (part: Partial<Item>, field?: string) => void }

const LIKES = ['', 'mail', 'link', 'phone', 'digits', 'letters', 'has', 'mask'] as const
const MEASURED = { short: 'letters', long: 'letters', many: 'count', number: 'number', date: 'day', time: 'time' } as const

export const canCheck = ({ kind }: Item): boolean => kind in MEASURED

export function Bound({ item, end, onChange }: PartProps & { end: 'low' | 'high' }) {
  const t = useT()
  const locale = useLocale()
  const { check, kind } = item
  const set = (text: string) => onChange({ check: { ...check, [end]: text } }, `check.${end}`)
  if (kind === 'date') return <DateField label={t(`check.day.${end}`)} value={check[end]} onChange={set} />
  if (kind === 'time') return <TimeField label={t(`check.day.${end}`)} value={check[end]} onChange={set} />
  const measure = kind === 'number' ? 'number' : kind === 'many' ? 'count' : 'letters'
  return <TextField label={t(`check.${measure}.${end}`)} value={check[end]} maxLength={20} onChange={(text) => set(kind === 'number' ? numberOf(text, locale) : text.replace(/\D/g, ''))} />
}

export function Checks({ item, onChange }: PartProps) {
  const t = useT()
  const { check, kind } = item
  const isText = kind === 'short' || kind === 'long'
  const set = (part: Partial<Check>, field: string) => onChange({ check: { ...check, ...part } }, `check.${field}`)
  const isOn = JSON.stringify({ ...check, words: '' }) !== JSON.stringify(NO_CHECK)
  return (
    <Stack gap={2}>
      {kind === 'short' ? <Select label={t('check.like')} value={check.like} options={LIKES.map((value) => ({ value, label: t(`check.like.${value || 'any'}`) }))} onChange={(like) => set({ like, mask: '' }, 'like')} /> : null}
      {check.like === 'has' ? <TextField label={t('check.has')} value={check.mask} maxLength={200} onChange={(mask) => set({ mask }, 'mask')} /> : null}
      {check.like === 'mask' ? <TextField label={t('check.mask')} hint={t('check.mask.hint')} value={check.mask} maxLength={50} onChange={(mask) => set({ mask }, 'mask')} /> : null}
      <Row gap={2} wrap>
        <Bound item={item} end="low" onChange={onChange} />
        <Bound item={item} end="high" onChange={onChange} />
      </Row>
      {kind === 'number' ? <Switch label={t('check.whole')} checked={check.whole} onChange={(whole) => set({ whole }, 'whole')} /> : null}
      {isOn && (isText || kind === 'number') ? <TextField label={t('check.words')} hint={t('check.words.hint')} value={check.words} maxLength={200} onChange={(words) => set({ words }, 'words')} /> : null}
    </Stack>
  )
}
