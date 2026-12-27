import { Select, Stack, Text, TextField } from '@a-cloud/ui'
import { minutesText, parseMinutes, useText } from './model.ts'
import { OwnInput } from './own-field.tsx'
import { linkOf, makingOf, spendingOf, valueOf } from './rule-given.ts'
import type { Config, Person } from './types.ts'

const LINKS = ['relates', 'blocks', 'duplicates', 'clones']
const NOTE_LETTERS = 500

type Part = { argument: string; onChange: (argument: string) => void }

function LinkPart({ argument, onChange }: Part) {
  const t = useText()
  const given = linkOf(argument)
  const set = (changes: Partial<typeof given>) => onChange(JSON.stringify({ ...given, ...changes }))
  return (
    <>
      <Select compact label={t('prj.rule.link')} value={given.kind} options={LINKS.map((kind) => ({ value: kind, label: t(`prj.link.${kind}`) }))} onChange={(kind) => set({ kind })} />
      <TextField label={t('prj.rule.linkKey')} placeholder="HARB-12" maxLength={30} value={given.key} onChange={(key) => set({ key })} />
    </>
  )
}

function MakePart({ argument, config, alone, onChange }: Part & { config: Config; alone: boolean }) {
  const t = useText()
  const given = makingOf(argument)
  const set = (changes: Partial<typeof given>) => onChange(JSON.stringify({ ...given, ...changes }))
  const types = config.types.filter((type) => type.level < 2)
  return (
    <Stack gap={2}>
      <Select label={t('prj.field.type')} value={String(given.typeId)} options={types.map((type) => ({ value: String(type.id), label: type.name }))} onChange={(type) => set({ typeId: Number(type) })} />
      <TextField label={t('prj.field.summary')} maxLength={255} value={given.summary} onChange={(summary) => set({ summary })} />
      <TextField label={t('prj.description')} multiline maxLength={1000} value={given.description} onChange={(description) => set({ description })} />
      {alone ? null : <Select label={t('prj.rule.tie')} value={given.tie} options={[{ value: '', label: t('prj.rule.tieNone') }, ...LINKS.map((kind) => ({ value: kind, label: t(`prj.link.${kind}`) }))]} onChange={(tie) => set({ tie })} />}
    </Stack>
  )
}

function TimePart({ argument, onChange }: Part) {
  const t = useText()
  const given = spendingOf(argument)
  const set = (changes: Partial<typeof given>) => onChange(JSON.stringify({ ...given, ...changes }))
  return (
    <>
      <TextField label={t('prj.rule.minutes')} placeholder="1h 30m" value={given.minutes === 0 ? '' : minutesText(given.minutes)} onCommit={(text) => set({ minutes: parseMinutes(text) ?? 0 })} />
      <TextField label={t('prj.rule.note')} maxLength={NOTE_LETTERS} value={given.note} onChange={(note) => set({ note })} />
    </>
  )
}

function ValuePart({ argument, config, people, onChange }: Part & { config: Config; people: Person[] }) {
  const t = useText()
  const given = valueOf(argument)
  const field = config.fields.find((entry) => entry.id === given.field)
  const set = (changes: Partial<typeof given>) => onChange(JSON.stringify({ ...given, ...changes }))
  if (config.fields.length === 0) return <Text tone="muted">{t('prj.rule.noFields')}</Text>
  return (
    <>
      <Select compact label={t('prj.rule.field')} value={String(given.field)} options={config.fields.map((entry) => ({ value: String(entry.id), label: entry.name }))} onChange={(id) => set({ field: Number(id), value: null })} />
      {field ? <OwnInput key={field.id} field={field} value={given.value} people={people} onChange={(value) => set({ value })} /> : null}
    </>
  )
}

export const GIVEN: readonly string[] = ['link', 'create', 'log', 'value']

export function RuleGiven({ kind, ...part }: Part & { kind: string; config: Config; people: Person[]; alone: boolean }) {
  if (kind === 'link') return <LinkPart {...part} />
  if (kind === 'create') return <MakePart {...part} />
  if (kind === 'log') return <TimePart {...part} />
  return <ValuePart {...part} />
}
