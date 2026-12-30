import { Button, Row, Stack, Switch, Table, TextField, useState, useT } from '@a-cloud/ui'
import { END } from '../ask/flow.ts'
import { newId, type Choice, type Item } from '../shared/types.ts'

type Props = { item: Item; sections: Item[]; quiz: boolean; onChange: (part: Partial<Item>, field?: string) => void }
type Named = { id: string; text: string }

const YES = 'yes'
const MOST = { options: 100, rows: 20 }

export function moved<T extends Named>(list: T[], id: string, way: string): T[] {
  const at = list.findIndex((one) => one.id === id)
  const to = way === 'up' ? at - 1 : at + 1
  const [one, other] = [list[at], list[to]]
  if (!one || !other) return list
  return list.map((entry, place) => (place === at ? other : place === to ? one : entry))
}

const useMoves = () => {
  const t = useT()
  return (at: number, count: number) => [
    { id: 'up', icon: 'arrow-up' as const, label: t('up'), disabled: at === 0 },
    { id: 'down', icon: 'arrow-down' as const, label: t('down'), disabled: at === count - 1 },
    { id: 'delete', icon: 'trash' as const, label: t('delete'), danger: true },
  ]
}

function Several({ onAdd }: { onAdd: (lines: string[]) => void }) {
  const t = useT()
  const [text, setText] = useState<string | null>(null)
  if (text === null) return <Button variant="quiet" onPress={() => setText('')}>{t('option.several')}</Button>
  const add = () => {
    onAdd(text.split('\n').map((line) => line.trim().slice(0, 200)).filter((line) => line !== ''))
    setText(null)
  }
  return (
    <Stack gap={2}>
      <TextField label={t('option.lines')} multiline autoFocus value={text} onChange={setText} />
      <Row gap={2}>
        <Button variant="filled" onPress={add}>{t('add')}</Button>
        <Button variant="text" onPress={() => setText(null)}>{t('cancel')}</Button>
      </Row>
    </Stack>
  )
}

export function OptionTable({ item, sections, quiz, onChange }: Props) {
  const t = useT()
  const movesOf = useMoves()
  const { options } = item
  const isGrid = item.kind === 'grid'
  const [hasPlaces, setPlaces] = useState(options.some((option) => option.places !== null))
  const [hasGoals, setGoals] = useState(options.some((option) => option.goto !== ''))
  const mayLead = (item.kind === 'one' || item.kind === 'drop') && (sections.length > 0 || hasGoals)
  const goals = [{ value: '', label: t('goto.next') }, ...sections.map((section) => ({ value: section.id, label: section.title || t('ask.section') })), { value: END, label: t('goto.end') }]
  const rights = [{ value: '', label: '–' }, { value: YES, label: t('quiz.right') }]
  const set = (next: Choice[], field?: string) => onChange({ options: next }, field)
  const add = (texts: string[]) => set([...options, ...texts.map((text) => ({ id: newId(), text, places: null, goto: '' }))].slice(0, MOST.options))
  const change = (id: string, part: Partial<Choice>) => set(options.map((option) => (option.id === id ? { ...option, ...part } : option)))
  const edit = ({ row, column, text }: { row: string; column: string; text: string }) => {
    if (column === 'text') change(row, { text: text.slice(0, 200) })
    else if (column === 'places') change(row, { places: /^\d{1,6}$/.test(text.trim()) ? Number(text) : null })
    else if (column === 'goto') change(row, { goto: text })
    else onChange({ right: text === YES ? [...item.right, row] : item.right.filter((id) => id !== row) })
  }
  const act = ({ row, action }: { row: string; action: string }) => set(action === 'delete' ? options.filter(({ id }) => id !== row) : moved(options, row, action))
  const drop = (part: Partial<Choice>) => set(options.map((option) => ({ ...option, ...part })))
  const showsPlaces = hasPlaces && !isGrid
  return (
    <Stack gap={2}>
      <Table
        label={t(isGrid ? 'grid.columns' : 'options')}
        columns={[
          { key: 'text', title: t(isGrid ? 'grid.columns' : 'options'), grow: 'small' },
          ...(quiz && !isGrid ? [{ key: 'right', title: t('quiz.answer'), choices: rights }] : []),
          ...(showsPlaces ? [{ key: 'places', title: t('option.places') }] : []),
          ...(mayLead && hasGoals ? [{ key: 'goto', title: t('goto'), choices: goals }] : []),
        ]}
        rows={options.map((option, at) => ({
          id: option.id,
          cells: [
            { text: option.text, edit: true as const },
            ...(quiz && !isGrid ? [{ value: item.right.includes(option.id) ? YES : '' }] : []),
            ...(showsPlaces ? [{ text: option.places === null ? '' : String(option.places), edit: true as const }] : []),
            ...(mayLead && hasGoals ? [{ value: goals.some(({ value }) => value === option.goto) ? option.goto : '' }] : []),
          ],
          actions: movesOf(at, options.length),
        }))}
        adding={options.length < MOST.options ? t(isGrid ? 'grid.column.add' : 'option.add') : undefined}
        onAdd={(text) => add([text.slice(0, 200)])}
        onEdit={edit}
        onAction={act}
      />
      <Several onAdd={add} />
      {isGrid ? null : <Switch label={t('option.other')} checked={item.other} onChange={(other) => onChange({ other })} />}
      {isGrid ? null : <Switch label={t('option.mixed')} checked={item.mixed} onChange={(mixed) => onChange({ mixed })} />}
      {isGrid ? null : <Switch label={t('option.limit')} checked={hasPlaces} onChange={(isOn) => (setPlaces(isOn), isOn ? undefined : drop({ places: null }))} />}
      {mayLead ? <Switch label={t('option.lead')} checked={hasGoals} onChange={(isOn) => (setGoals(isOn), isOn ? undefined : drop({ goto: '' }))} /> : null}
    </Stack>
  )
}

export function RowTable({ item, onChange }: Pick<Props, 'item' | 'onChange'>) {
  const t = useT()
  const movesOf = useMoves()
  const { rows } = item
  return (
    <Stack gap={2}>
      <Table
        label={t('grid.rows')}
        columns={[{ key: 'text', title: t('grid.rows'), grow: 'small' }]}
        rows={rows.map((row, at) => ({ id: row.id, cells: [{ text: row.text, edit: true as const }], actions: movesOf(at, rows.length) }))}
        adding={rows.length < MOST.rows ? t('grid.row.add') : undefined}
        onAdd={(text) => onChange({ rows: [...rows, { id: newId(), text: text.slice(0, 200) }] })}
        onEdit={({ row, text }) => onChange({ rows: rows.map((one) => (one.id === row ? { ...one, text: text.slice(0, 200) } : one)) })}
        onAction={({ row, action }) => onChange({ rows: action === 'delete' ? rows.filter(({ id }) => id !== row) : moved(rows, row, action) })}
      />
      <Switch label={t('grid.many')} checked={item.many} onChange={(many) => onChange({ many })} />
    </Stack>
  )
}
