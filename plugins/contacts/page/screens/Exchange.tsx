import { AppHeader, Button, FileField, Form, Row, Section, Select, Text, useForm, useState, useT, useVisit } from '@a-cloud/ui'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { count, fill } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import { canWrite, usual, type FrameData } from '../shared/types.ts'

export type ExchangeData = { frame: FrameData; ids: string; label: string; book: string }

function Import({ frame }: { frame: FrameData }) {
  const t = useT()
  const books = frame.books.filter(canWrite)
  const form = useForm({ book: usual(frame.books)?.id ?? '', label: '' })
  if (books.length === 0) return null
  return (
    <Section title={t('import')} hint={t('import.hint')}>
      <Form label={t('import')} error={form.error} onSubmit={() => form.post('/import')}>
        <FileField label={t('import.file')} accept=".vcf,.vcard,.csv" {...form.files} />
        {books.length > 1 ? <Select label={t('book')} {...form.field('book')} options={books.map((book) => ({ value: book.id, label: book.name }))} /> : null}
        {frame.labels.length > 0 ? <Select label={t('import.label')} {...form.field('label')} options={[{ value: '', label: t('import.label.none') }, ...frame.labels.map((label) => ({ value: label.name, label: label.name }))]} /> : null}
        <Row>
          <Button type="submit" variant="filled" disabled={form.processing}>
            {t(form.processing ? 'import.reading' : 'import')}
          </Button>
        </Row>
      </Form>
    </Section>
  )
}

function Export({ frame, ids, label, book }: ExchangeData) {
  const t = useT()
  const visit = useVisit()
  const chosen = ids === '' ? 0 : ids.split(',').length
  const [source, setSource] = useState(chosen > 0 ? 'ids' : label !== '' ? `label:${label}` : book !== '' ? `book:${book}` : '')
  const [format, setFormat] = useState('vcard')
  const sources = [
    ...(chosen > 0 ? [{ value: 'ids', label: fill(t('export.chosen'), { n: chosen }) }] : []),
    { value: '', label: fill(t('export.all'), { n: count(t, frame.total) }) },
    ...frame.labels.map((one) => ({ value: `label:${one.name}`, label: fill(t('export.label'), { name: one.name, n: count(t, one.count) }) })),
    ...(frame.books.length > 1 ? frame.books.map((one) => ({ value: `book:${one.id}`, label: fill(t('export.book'), { name: one.name, n: count(t, one.count) }) })) : []),
  ]
  const run = () => {
    const [kind, ...rest] = source.split(':')
    const value = rest.join(':')
    void visit('get', withQuery('/export', { format, ids: kind === 'ids' ? ids : '', label: kind === 'label' ? value : '', book: kind === 'book' ? value : '' }))
  }
  return (
    <Section title={t('export')} hint={t('export.hint')}>
      <Form label={t('export')} onSubmit={run}>
        <Select label={t('export.what')} value={source} options={sources.slice(0, 500)} onChange={setSource} />
        <Select label={t('export.format')} value={format} options={['vcard', 'google', 'outlook'].map((value) => ({ value, label: t(`format.${value}`) }))} onChange={setFormat} />
        <Row>
          <Button type="submit" variant="filled">
            {t('export')}
          </Button>
        </Row>
      </Form>
    </Section>
  )
}

export function Exchange(data: ExchangeData) {
  const t = useT()
  const act = useAct()
  const here = withQuery('/exchange', { ids: data.ids, label: data.label, book: data.book })
  const first = data.ids + data.label + data.book !== ''
  return (
    <Frame title={t('nav.exchange')} frame={data.frame} at="exchange" act={act} here={here} readable>
      <AppHeader title={t('nav.exchange')} />
      {first ? null : <Import frame={data.frame} />}
      {data.frame.total > 0 ? <Export {...data} /> : <Text tone="muted">{t('export.nothing')}</Text>}
    </Frame>
  )
}
