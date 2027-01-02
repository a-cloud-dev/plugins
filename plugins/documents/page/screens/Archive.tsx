import { Button, Dialog, Row, Stack, Text, TextField, useFormat, useState, useT } from '@a-cloud/ui'
import { post, put, type Row as Paper, type Shelf } from '../generated.ts'
import { written } from './numbers.ts'
import type { Browsing } from './useShelf.ts'

const USUAL = 'ASN'

type Given = 'kept' | 'taken' | 'wrong'

export function ArchiveSetup({ shelf, browsing, onLabels, onClose }: { shelf: Shelf; browsing: Browsing; onLabels: () => void; onClose: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const { act } = browsing
  const { archive } = shelf
  const [prefix, setPrefix] = useState(archive?.prefix ?? USUAL)
  const letters = prefix.trim().toUpperCase()
  const isRight = /^[A-Z]{1,10}$/.test(letters)
  const change = async (on: boolean) => {
    if (await act.run('put', put('/archive'), { on, prefix: on ? letters : (archive?.prefix ?? USUAL), printed: null }, { done: on ? 'archive.on' : 'archive.off' })) onClose()
  }
  return (
    <Dialog title={t('archive')} open onClose={onClose} confirm={{ label: t(archive ? 'save' : 'archive.start'), disabled: !isRight || letters === archive?.prefix }} onConfirm={() => void change(true)}>
      <Stack gap={3}>
        <Text>{t('archive.text')}</Text>
        <TextField label={t('archive.prefix')} value={prefix} maxLength={10} error={isRight ? undefined : t('archive.prefix.wrong')} hint={fill('archive.prefix.text', { example: written(isRight ? letters : USUAL, 12) })} onChange={setPrefix} />
        {archive ? (
          <>
            <Text tone="muted">{archive.last > 0 ? fill('archive.last', { last: written(archive.prefix, archive.last) }) : t('archive.none')}</Text>
            <Row gap={2} wrap>
              <Button onPress={onLabels}>{t('labels')}</Button>
              <Button variant="text" onPress={() => void change(false)}>{t('archive.stop')}</Button>
            </Row>
          </>
        ) : null}
      </Stack>
    </Dialog>
  )
}

export function ArchiveNumber({ row, shelf, browsing }: { row: Paper; shelf: Shelf; browsing: Browsing }) {
  const t = useT()
  const { fill } = useFormat()
  const { archive } = shelf
  const { act } = browsing
  const [said, setSaid] = useState('')
  if (!archive || !row.archived) return null
  const { number, label } = row.archived
  const shown = number === null ? '' : written(archive.prefix, number)
  const give = async (text: string | null) => {
    setSaid('')
    const given = await act.ask<Given>('post', post(`/documents/${row.id}/archived`), { text })
    if (given === 'taken') setSaid(t(text === null ? 'archive.full' : 'archive.taken'))
    if (given === 'wrong') setSaid(t('archive.wrong'))
    if (given === 'kept') browsing.refresh()
  }
  return (
    <Stack gap={1}>
      <TextField key={`${row.id}-${shown}`} label={t('archive.number')} value={shown} error={said || undefined} onCommit={(text) => (text.trim() === shown ? setSaid('') : void give(text))} />
      {number === null && label === null ? <Button variant="text" onPress={() => void give(null)}>{t('archive.next')}</Button> : null}
      {label === null ? null : (
        <Row gap={2} wrap>
          <Text tone="muted" size="small">{fill('archive.label', { label: written(archive.prefix, label) })}</Text>
          <Button variant="text" onPress={() => void give(String(label))}>{t('archive.take')}</Button>
        </Row>
      )}
    </Stack>
  )
}
