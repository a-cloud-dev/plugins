import { Button, Form, Row, Section, Select, Text, useState, useFormat, useT } from '@a-cloud/ui'
import { Bring } from '../parts/Bring.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { withQuery } from '../shared/paths.ts'
import { canWrite, type FrameData } from '../shared/types.ts'

type ExchangeData = { frame: FrameData; problem: string; label: string; book: string }

function Export({ frame, label, book, act }: Omit<ExchangeData, 'problem'> & { act: Act }) {
  const t = useT()
  const { fill, count } = useFormat()
  const [source, setSource] = useState(label !== '' ? `label:${label}` : book !== '' ? `book:${book}` : '')
  const [format, setFormat] = useState('vcard')
  const sources = [
    { value: '', label: fill('export.all', { n: count(frame.total) }) },
    ...frame.labels.map((one) => ({ value: `label:${one.name}`, label: fill('export.label', { name: one.name, n: count(one.count) }) })),
    ...(frame.books.length > 1 ? frame.books.map((one) => ({ value: `book:${one.id}`, label: fill('export.book', { name: one.name, n: count(one.count) }) })) : []),
  ]
  const run = () => {
    const [kind, ...rest] = source.split(':')
    const value = rest.join(':')
    void act.go('/export', { format, label: kind === 'label' ? value : '', book: kind === 'book' ? value : '' })
  }
  return (
    <Section title={t('export')} hint={t('export.hint')}>
      <Form label={t('export')} onSubmit={run}>
        <Select label={t('export.what')} value={source} options={sources.slice(0, 500)} onChange={setSource} />
        <Select label={t('export.format')} value={format} options={['vcard', 'vcard4', 'google', 'outlook'].map((value) => ({ value, label: t(`format.${value}`) }))} onChange={setFormat} />
        <Row>
          <Button type="submit" variant="filled" disabled={act.busy}>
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
  const here = withQuery('/exchange', { label: data.label, book: data.book })
  const first = data.label + data.book !== ''
  return (
    <Frame title={t('nav.exchange')} frame={data.frame} at="exchange" act={act} here={here} readable>
      {first || !data.frame.books.some(canWrite) ? null : <Bring problem={data.problem} />}
      {data.frame.total > 0 ? <Export {...data} act={act} /> : <Text tone="muted">{t('export.nothing')}</Text>}
    </Frame>
  )
}
