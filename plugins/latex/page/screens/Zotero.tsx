import { Button, Callout, DateText, Dialog, Form, Row, Select, Stack, Text, TextField, useEffect, useState, useT } from '@a-cloud/ui'
import type { useBring } from './bring.ts'
import { useZotero, type Shelf, type Shelves } from './shelving.ts'

type Work = ReturnType<typeof useZotero>
type Props = { id: string; bring: ReturnType<typeof useBring>; onClose: () => void }

const KEYS = 'https://www.zotero.org/settings/keys/new'

function Keying({ work, isRefused }: { work: Work; isRefused: boolean }) {
  const t = useT()
  const [key, setKey] = useState('')
  const enter = () => void work.enter(key).then((isDone) => isDone && setKey(''))
  return (
    <Form onSubmit={enter}>
      <Stack gap={2}>
        <Text>{t(isRefused ? 'zotero.dead' : 'zotero.about')}</Text>
        <TextField label={t('zotero.key')} value={key} hint={t('code.key.hint')} maxLength={4000} onChange={setKey} />
        <Row><Button variant="text" to={KEYS}>{t('code.key.make')}</Button></Row>
        <Button type="submit" variant="filled" disabled={work.isBusy || key.trim() === ''}>{t(work.isBusy ? 'code.busy' : 'code.key.keep')}</Button>
      </Stack>
    </Form>
  )
}

function Lists({ work, held }: { work: Work; held: Shelves }) {
  const t = useT()
  const [picked, setPicked] = useState(held.source)
  const named = ({ source, name }: Shelf) => (source.startsWith('users/') && name === '' ? t('zotero.mine') : name)
  const options = held.shelves.map((shelf) => ({ value: shelf.source, label: shelf.inside ? `– ${named(shelf)}` : named(shelf) }))
  const shelf = held.shelves.find(({ source }) => source === picked) ?? held.shelves[0]
  const isAgain = shelf !== undefined && shelf.source === held.source
  return (
    <Stack gap={3}>
      {held.at ? <Row wrap><Text>{held.name}</Text><Text tone="muted">{t('zotero.at')}</Text><DateText value={held.at} show="relative" /></Row> : null}
      {shelf ? <Select label={t('zotero.list')} value={shelf.source} options={options} onChange={setPicked} /> : null}
      {held.isCut ? <Text tone="muted">{t('zotero.cut')}</Text> : null}
      <Text tone="muted">{t('zotero.how')}</Text>
      {shelf ? <Button variant="filled" disabled={work.isBusy} onPress={() => void work.fetch({ source: shelf.source, name: named(shelf) })}>{t(work.isBusy ? 'code.fetching' : isAgain ? 'zotero.again' : 'zotero.fetch')}</Button> : null}
      <Row><Button variant="text" disabled={work.isBusy} onPress={() => void work.enter('')}>{t('code.key.drop')}</Button></Row>
    </Stack>
  )
}

export function Zotero({ id, bring, onClose }: Props) {
  const t = useT()
  const work = useZotero(id, bring)
  const { held } = work
  useEffect(() => void work.load(), [])
  return (
    <Dialog title={t('zotero')} open onClose={onClose}>
      <Stack gap={3}>
        {work.done ? <Callout tone="success"><Text>{t('zotero.done')}</Text></Callout> : null}
        {work.done && work.done.count > 0 ? <Callout tone="warning"><Text>{[t('zotero.missing').replace('{count}', String(work.done.count)), work.done.names.join(', ') + (work.done.count > work.done.names.length && work.done.names.length > 0 ? ' …' : '')].filter(Boolean).join(' ')}</Text></Callout> : null}
        {work.wrong ? <Callout tone="danger"><Text>{work.wrong}</Text></Callout> : null}
        {held === null && !work.wrong ? <Text tone="muted">{t('code.busy')}</Text> : null}
        {held && (!held.hasKey || held.isRefused) ? <Keying work={work} isRefused={held.isRefused} /> : null}
        {held && held.hasKey && !held.isRefused ? <Lists work={work} held={held} /> : null}
      </Stack>
    </Dialog>
  )
}
