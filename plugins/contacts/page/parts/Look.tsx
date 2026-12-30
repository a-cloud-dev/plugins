import { Button, Checkbox, Row, Section, Select, Table, useState, useFormat, useT, useNarrow, useVisit, type Format } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { pageOf, short, turned, type Texts } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import { bookTitle, canWrite, type FrameData, type Report, type Seen } from '../shared/types.ts'

const PER_PAGE = 25
const STATES = ['new', 'known', 'alike']

function stateOf(t: Texts, { fill }: Format, seen: Seen): string {
  if (seen.state === 'alike') return fill('look.alike', { name: short(seen.like_name, 100) })
  return t(STATES.includes(seen.state) ? `look.${seen.state}` : `import.why.${seen.state}`)
}

function nameOf(seen: Seen, { fill }: Format, below: string) {
  const text = short(seen.name, 200) || fill('import.entry', { n: seen.place })
  return below === '' ? text : { text, below }
}

function Everyone({ report }: { report: Report }) {
  const t = useT()
  const format = useFormat()
  const visit = useVisit()
  const isNarrow = useNarrow()
  const { rows, page } = report.sight ?? { rows: [], page: 0 }
  const columns = [
    { key: 'name', title: t('column.name'), grow: true },
    { key: 'email', title: t('column.email'), grow: true, hideOnNarrow: true },
    { key: 'phone', title: t('column.phone'), hideOnNarrow: true },
    { key: 'state', title: t('look.state'), grow: true, hideOnNarrow: true },
  ]
  const shown = rows.map((seen) => ({
    id: String(seen.place),
    cells: [nameOf(seen, format, isNarrow ? stateOf(t, format, seen) : seen.company), seen.email, seen.phone, stateOf(t, format, seen)],
  }))
  return (
    <Table
      label={t('look.people')}
      columns={columns}
      rows={shown}
      page={pageOf({ page, total: report.total }, PER_PAGE)}
      onPage={(way) => void visit('get', withQuery(`/import/${report.id}`, { page: turned(page, way) }))}
    />
  )
}

export function Look({ frame, report, act }: { frame: FrameData; report: Report; act: Act }) {
  const t = useT()
  const { many } = useFormat()
  const visit = useVisit()
  const books = frame.books.filter(canWrite)
  const [book, setBook] = useState(report.book)
  const [label, setLabel] = useState('')
  const [isWithout, setWithout] = useState(false)
  const begin = () => act.run('post', `/import/${report.id}`, { book, label, without_alike: isWithout })
  return (
    <>
      <Section title={many('look.title', report.total)} hint={t('look.hint')}>
        {books.length > 1 ? <Select label={t('book')} value={book} options={books.map((one) => ({ value: one.id, label: bookTitle(one) }))} onChange={setBook} /> : null}
        {frame.labels.length > 0 ? (
          <Select label={t('import.label')} value={label} options={[{ value: '', label: t('import.label.none') }, ...frame.labels.slice(0, 499).map((one) => ({ value: one.name, label: one.name }))]} onChange={setLabel} />
        ) : null}
        <Checkbox label={t('look.without')} checked={isWithout} onChange={setWithout} />
        <Row>
          <Button variant="filled" disabled={act.busy} onPress={() => void begin()}>
            {t('import')}
          </Button>
          <Button variant="text" disabled={act.busy} onPress={() => void visit('delete', `/import/${report.id}`)}>
            {t('cancel')}
          </Button>
        </Row>
      </Section>
      <Everyone report={report} />
    </>
  )
}
