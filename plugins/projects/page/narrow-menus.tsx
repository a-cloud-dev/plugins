import { Button, Checkbox, MultiSelectField, Popover, ToggleChip, useCall, useEffect, useNarrow, useState } from '@a-cloud/ui'
import { get } from './generated.ts'
import { PRIORITIES, useText } from './model.ts'
import { NARROWED, readQuery, writeQuery, type Narrowed } from './narrowing.ts'
import type { Known } from './suggest.ts'
import type { Config } from './types.ts'

const MOST_TICKS = 12
const ME = 'currentUser()'
const NOBODY = 'EMPTY'

type Option = { value: string; label: string }

type MenusProps = { query: string; project: string; config?: Config; onQuery: (query: string) => void }

function useWords(project: string): Known | undefined {
  const call = useCall()
  const [known, setKnown] = useState<Known | undefined>(undefined)
  useEffect(() => void call('get', get(`/words?project=${project}` as '/words')).then(({ data }) => { if (data !== undefined) setKnown(data as Known) }), [project])
  return known
}

function useOptions({ project, config }: MenusProps): Record<Narrowed, Option[]> {
  const t = useText()
  const known = useWords(project)
  const plain = (names: readonly string[]) => names.map((name) => ({ value: name, label: name }))
  return {
    status: plain(config?.statuses.map((status) => status.name) ?? known?.status ?? []),
    type: plain(config?.types.map((type) => type.name) ?? known?.kind ?? []),
    assignee: [{ value: ME, label: t('prj.narrow.me') }, { value: NOBODY, label: t('prj.unassigned') }, ...plain(known?.people ?? [])],
    priority: PRIORITIES.map(({ key }) => ({ value: key.split('.').at(-1)!, label: t(key) })),
    labels: plain(known?.labels ?? []),
  }
}

const same = (one: string, other: string) => one.toLowerCase() === other.toLowerCase()

function Choice({ title, options, chosen, onChange }: { title: string; options: Option[]; chosen: string[]; onChange: (values: string[]) => void }) {
  if (options.length > MOST_TICKS) return <MultiSelectField label={title} values={chosen} options={options} onChange={onChange} />
  const flip = (value: string, on: boolean) => onChange(on ? [...chosen, value] : chosen.filter((entry) => entry !== value))
  return <>{options.map(({ value, label }) => <Checkbox key={value} label={label} checked={chosen.includes(value)} onChange={(on) => flip(value, on)} />)}</>
}

export function NarrowMenus(props: MenusProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const { query, onQuery } = props
  const known = useOptions(props)
  const read = readQuery(query)
  const titles = { status: t('prj.field.status'), type: t('prj.field.type'), assignee: t('prj.field.assignee'), priority: t('prj.field.priority'), labels: t('prj.field.labels') }
  const parts = NARROWED.map((field) => {
    const missing = read.chosen[field].filter((value) => !known[field].some((option) => same(option.value, value)))
    const options = [...known[field], ...missing.map((value) => ({ value, label: value }))]
    const chosen = options.filter((option) => read.chosen[field].some((value) => same(option.value, value)))
    const change = (values: string[]) => onQuery(writeQuery({ ...read, chosen: { ...read.chosen, [field]: values } }))
    return { field, options, chosen, change }
  }).filter(({ options }) => options.length > 0)
  const count = parts.reduce((sum, { chosen }) => sum + chosen.length, 0)
  const clear = () => onQuery(writeQuery({ ...read, chosen: { status: [], type: [], assignee: [], priority: [], labels: [] } }))
  if (isNarrow) {
    return (
      <Popover label={count === 0 ? t('prj.board.narrow') : t('prj.board.narrowed', { n: count })}>
        {parts.map(({ field, options, chosen, change }) => <MultiSelectField key={field} label={titles[field]} values={chosen.map(({ value }) => value)} options={options} onChange={change} />)}
        {count === 0 ? null : <Button variant="text" onPress={clear}>{t('prj.board.filterClear')}</Button>}
      </Popover>
    )
  }
  const flip = (on: boolean) => onQuery(writeQuery({ ...read, chosen: { ...read.chosen, assignee: on ? [...read.chosen.assignee, ME] : read.chosen.assignee.filter((value) => !same(value, ME)) } }))
  const others = (chosen: Option[]) => chosen.filter(({ value }) => value !== ME)
  const named = (field: Narrowed, chosen: Option[]) => (chosen.length === 0 ? titles[field] : chosen.length === 1 ? `${titles[field]}: ${chosen[0]!.label}` : `${titles[field]} (${chosen.length})`)
  return (
    <>
      <ToggleChip label={t('prj.filter.mine')} pressed={read.chosen.assignee.some((value) => same(value, ME))} onChange={flip} />
      {parts.map(({ field, options, chosen, change }) => (
        <Popover key={field} label={named(field, others(chosen))}>
          <Choice title={titles[field]} options={options} chosen={chosen.map(({ value }) => value)} onChange={change} />
        </Popover>
      ))}
      {count === 0 ? null : <Button variant="text" onPress={clear}>{t('prj.board.filterClear')}</Button>}
    </>
  )
}
