import { FileField, Menu, Row, Section, Select, Stack, Switch, TextField, useFormat, useState, useT } from '@a-cloud/ui'
import { END } from '../ask/flow.ts'
import { SIGNS } from '../shared/kinds.ts'
import { hasOptions, isAsked, KINDS, NO_CHECK, type Item, type Kind } from '../shared/types.ts'
import { canCheck, Checks, type PartProps } from './Checks.tsx'
import { OptionTable, RowTable } from './Options.tsx'
import { QuizPart } from './Quiz.tsx'
import { decidersOf, ShownWhen } from './When.tsx'

type Props = PartProps & { items: Item[]; quiz: boolean; isNew: boolean; onPicture: (file: string) => void }

const isKind = (value: string): value is Kind => KINDS.some((kind) => kind === value)

function kept(item: Item, kind: Kind): Partial<Item> {
  const isRated = kind === 'scale' || kind === 'stars'
  return { kind, check: NO_CHECK, right: hasOptions(item.kind) && hasOptions(kind) ? item.right : [], ...(isRated ? { high: Math.max(3, item.high), low: Math.min(1, item.low) } : {}) }
}

function Steps({ item, onChange }: PartProps) {
  const t = useT()
  const upTo = (from: number) => Array.from({ length: 11 - from }, (_, at) => ({ value: String(from + at), label: String(from + at) }))
  const high = <Select label={t(item.kind === 'stars' ? 'stars.high' : 'scale.high')} value={String(item.high)} options={upTo(item.kind === 'stars' ? 3 : 2)} onChange={(value) => onChange({ high: Number(value) })} />
  if (item.kind === 'stars') return high
  return (
    <Stack gap={2}>
      <Row gap={2} wrap>
        <Select label={t('scale.low')} value={String(item.low)} options={['0', '1'].map((value) => ({ value, label: value }))} onChange={(value) => onChange({ low: Number(value) })} />
        {high}
      </Row>
      <TextField label={t('scale.low.words')} value={item.low_words} maxLength={200} onChange={(low_words) => onChange({ low_words }, 'low_words')} />
      <TextField label={t('scale.high.words')} value={item.high_words} maxLength={200} onChange={(high_words) => onChange({ high_words }, 'high_words')} />
    </Stack>
  )
}

function Next({ item, items, onChange }: PartProps & { items: Item[] }) {
  const t = useT()
  const later = items.slice(items.findIndex(({ id }) => id === item.id) + 1).filter(({ kind }) => kind === 'section')
  const goals = [{ value: '', label: t('goto.next') }, ...later.map(({ id, title }) => ({ value: id, label: title || t('ask.section') })), { value: END, label: t('goto.end') }]
  return <Select label={t('section.next')} value={goals.some(({ value }) => value === item.next) ? item.next : ''} options={goals} onChange={(next) => onChange({ next })} />
}

function Hole({ item, items, onChange }: PartProps & { items: Item[] }) {
  const t = useT()
  const before = items.slice(0, items.findIndex(({ id }) => id === item.id)).filter(({ kind }) => isAsked(kind) && kind !== 'file')
  if (before.length === 0) return null
  return <Menu label={t('hole')} items={before.slice(-50).map(({ id, title }) => ({ id, label: title || t('ask.untitled') }))} onChoose={(id) => onChange({ title: `${item.title} {{${id}}}`.trim() })} />
}

function Body({ item, items, quiz, onChange }: PartProps & { items: Item[]; quiz: boolean }) {
  const sections = items.slice(items.findIndex(({ id }) => id === item.id) + 1).filter(({ kind }) => kind === 'section')
  const table = <OptionTable item={item} sections={sections} quiz={quiz} onChange={onChange} />
  if (hasOptions(item.kind)) return table
  if (item.kind === 'grid') return <Stack gap={4}><RowTable item={item} onChange={onChange} />{table}</Stack>
  if (item.kind === 'scale' || item.kind === 'stars') return <Steps item={item} onChange={onChange} />
  if (item.kind === 'section') return <Next item={item} items={items} onChange={onChange} />
  return null
}

function More({ item, items, quiz, onChange, onPicture }: Omit<Props, 'isNew'>) {
  const t = useT()
  const before = decidersOf(items, item)
  const asked = isAsked(item.kind)
  return (
    <Stack gap={3}>
      {asked ? <TextField label={t('question.hint')} multiline value={item.hint} maxLength={5000} onChange={(hint) => onChange({ hint }, 'hint')} /> : null}
      {canCheck(item) ? <Checks item={item} onChange={onChange} /> : null}
      {before.length > 0 && item.kind !== 'section' ? <ShownWhen item={item} before={before} onChange={onChange} /> : null}
      {quiz && asked ? <QuizPart item={item} onChange={onChange} /> : null}
      {item.kind === 'section' ? null : <FileField label={t(item.picture === null ? 'picture.add' : 'picture.other')} accept="image/*" onChange={([file]) => (file ? onPicture(file.id) : undefined)} />}
      {asked && item.picture !== null ? <Switch label={t('picture.shown')} checked onChange={() => onChange({ picture: null })} /> : null}
    </Stack>
  )
}

export function Card(props: Props) {
  const t = useT()
  const { fill } = useFormat()
  const { item, items, quiz, isNew, onChange } = props
  const [isOpen, setOpen] = useState(item.kind === 'picture')
  const asked = isAsked(item.kind)
  const kinds = KINDS.filter((kind) => isAsked(kind) === asked)
  const count = [item.hint !== '' && asked, JSON.stringify(item.check) !== JSON.stringify(NO_CHECK), item.when.item !== '', item.points > 0, item.picture !== null].filter(Boolean).length
  return (
    <Stack gap={3}>
      <TextField label={t(asked ? 'question' : `kind.${item.kind}.title`)} autoFocus={isNew} value={item.title} maxLength={500} onChange={(title) => onChange({ title }, 'title')} />
      {asked ? null : <TextField label={t('text.body')} multiline value={item.hint} maxLength={5000} onChange={(hint) => onChange({ hint }, 'hint')} />}
      <Row gap={3} wrap>
        {asked ? <Select label={t('question.kind')} value={item.kind} options={kinds.map((kind) => ({ value: kind, label: t(`kind.${kind}`), mark: { kind: 'icon' as const, icon: SIGNS[kind], label: t(`kind.${kind}`) } }))} onChange={(kind) => (isKind(kind) ? onChange(kept(item, kind)) : undefined)} /> : null}
        {asked ? <Switch label={t('question.needed')} checked={item.needed} onChange={(needed) => onChange({ needed })} /> : null}
        <Hole item={item} items={items} onChange={onChange} />
      </Row>
      <Body item={item} items={items} quiz={quiz} onChange={onChange} />
      {item.kind === 'section' ? null : (
        <Section title={t('question.more')} open={isOpen} short={count === 0 ? undefined : fill('question.more.set', { n: count })} onFold={setOpen}>
          {isOpen ? <More {...props} /> : null}
        </Section>
      )}
    </Stack>
  )
}
