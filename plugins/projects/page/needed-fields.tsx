import { DateField, MultiSelectField, TextField } from '@a-cloud/ui'
import { numberOf, parseMinutes, useText } from './model.ts'
import { titleOf } from './own-columns.ts'
import { OwnInput, TYPED, type OwnValue } from './own-field.tsx'
import type { Config, Layout, Person } from './types.ts'

export type Extra = { texts: Record<string, string>; componentIds: number[]; versionIds: number[]; affectedIds: number[]; values: Record<string, OwnValue> }

export type Catalogue = Pick<Config, 'fields' | 'components' | 'versions'>

type NeededProps = { fields: string[]; needs?: string[]; catalogue: Catalogue; people: Person[]; extra: Extra; onChange: (extra: Extra) => void }

export const NO_EXTRA: Extra = { texts: {}, componentIds: [], versionIds: [], affectedIds: [], values: {} }

const written = (extra: Extra, id: string) => extra.texts[id]?.trim() ?? ''

export function startedWith(extra: Extra, start: Layout['start'], fields: Catalogue['fields']): Extra {
  const held = Object.entries(start?.values ?? {}).map(([id, value]) => ({ id, value, field: fields.find((entry) => String(entry.id) === id) }))
  const isTyped = (entry: (typeof held)[number]) => entry.field !== undefined && TYPED.includes(entry.field.kind)
  const texts = Object.fromEntries(held.filter(isTyped).map(({ id, value }) => [`field:${id}`, String(value)]))
  const values = Object.fromEntries(held.filter((entry) => entry.field && !isTyped(entry)).map(({ id, value }) => [id, value]))
  return { ...extra, texts: { ...texts, ...extra.texts }, values: { ...values, ...extra.values } }
}

export function sentWith(extra: Extra, fields: Catalogue['fields']) {
  const typed = fields.filter((field) => TYPED.includes(field.kind) && extra.texts[`field:${field.id}`] !== undefined)
  return {
    labels: written(extra, 'labels').split(/\s+/).filter(Boolean),
    points: numberOf(written(extra, 'points')),
    startDate: written(extra, 'startDate') || null,
    dueDate: written(extra, 'dueDate') || null,
    originalEstimate: parseMinutes(written(extra, 'originalEstimate')) ?? null,
    componentIds: extra.componentIds,
    versionIds: extra.versionIds,
    affectedIds: extra.affectedIds,
    values: { ...extra.values, ...Object.fromEntries(typed.map((field) => [field.id, field.kind === 'number' ? numberOf(written(extra, `field:${field.id}`)) : written(extra, `field:${field.id}`) || null])) },
  }
}

type Sent = ReturnType<typeof sentWith> & { assigneeId: string | null; description: object | null }

export function missingIn(needs: string[], sent: Sent): string[] {
  const held: Record<string, boolean> = {
    assignee: sent.assigneeId !== null,
    description: sent.description !== null,
    labels: sent.labels.length > 0,
    points: sent.points !== null,
    dueDate: sent.dueDate !== null,
    originalEstimate: sent.originalEstimate !== null,
    components: sent.componentIds.length > 0,
    fixVersions: sent.versionIds.length > 0,
  }
  const values: Record<string, OwnValue> = sent.values
  return needs.filter((need) => (need.startsWith('field:') ? (values[need.slice('field:'.length)] ?? null) === null : held[need] === false))
}

export function firstFields(layout: Layout | null | undefined): string[] {
  const begun = Object.keys(layout?.start?.values ?? {}).map((id) => `field:${id}`)
  return [...new Set([...(layout?.needs ?? []), ...begun])]
}

export function furtherFields(layout: Layout | null | undefined, { fields, components, versions }: Catalogue): string[] {
  const isOpen = versions.some((version) => !version.archived)
  const all = ['startDate', 'originalEstimate', ...(components.length > 0 ? ['components'] : []), ...(isOpen ? ['fixVersions', 'affectedVersions'] : []), ...fields.map((field) => `field:${field.id}`)]
  const taken = [...firstFields(layout), ...(layout?.hidden ?? [])]
  return all.filter((id) => !taken.includes(id))
}

export function Needed({ fields, needs = [], catalogue, people, extra, onChange }: NeededProps) {
  const t = useText()
  const set = (changes: Partial<Extra>) => onChange({ ...extra, ...changes })
  const write = (id: string, text: string) => set({ texts: { ...extra.texts, [id]: text } })
  const line = (id: string, label: string, isLong = false) => <TextField key={id} label={label} required={needs.includes(id)} multiline={isLong} maxLength={isLong ? 10000 : 2000} value={extra.texts[id] ?? ''} onChange={(text) => write(id, text)} />
  const several = (label: string, id: 'componentIds' | 'versionIds' | 'affectedIds', entries: { id: number; name: string }[]) => (
    <MultiSelectField key={id} label={label} values={extra[id].map(String)} options={entries.map((entry) => ({ value: String(entry.id), label: entry.name }))} onChange={(values) => set({ [id]: values.map(Number) })} />
  )
  const input = (need: string) => {
    const field = catalogue.fields.find((entry) => `field:${entry.id}` === need)
    if (field && TYPED.includes(field.kind)) return line(need, titleOf(field), field.kind === 'paragraph')
    if (field) return <OwnInput key={need} field={field} people={people} value={extra.values[field.id]} onChange={(value) => set({ values: { ...extra.values, [field.id]: value } })} />
    if (need === 'labels') return line(need, t('prj.field.labels'))
    if (need === 'points') return line(need, t('prj.field.points'))
    if (need === 'originalEstimate') return line(need, t('prj.field.estimate'))
    if (need === 'dueDate' || need === 'startDate') return <DateField key={need} label={t(`prj.field.${need}`)} value={extra.texts[need] ?? ''} onChange={(date) => write(need, date)} />
    if (need === 'components') return several(t('prj.field.components'), 'componentIds', catalogue.components)
    const versions = catalogue.versions.filter((version) => !version.archived)
    if (need === 'fixVersions') return several(t('prj.field.versions'), 'versionIds', versions)
    if (need === 'affectedVersions') return several(t('prj.field.affectedVersions'), 'affectedIds', versions)
    return null
  }
  return <>{fields.map(input)}</>
}
