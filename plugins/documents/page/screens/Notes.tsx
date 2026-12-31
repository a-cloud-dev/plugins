import { Button, Dialog, Row as Line, Stack, Text, TextField, useEffect, useFormat, useState, useT } from '@a-cloud/ui'
import { get, put, type Row, type Shelf } from '../generated.ts'
import type { Known, Remark } from './known.ts'
import { useSteps } from './steps.ts'
import type { Browsing } from './useShelf.ts'

const LONGEST = 5000

export function NoteSetting({ ids, note, browsing, onClose }: { ids: number[]; note?: Remark; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const [text, setText] = useState(note?.text ?? '')
  const keep = async () => {
    const done = note ? browsing.act.run('put', put(`/notes/${note.id}`), { text }) : browsing.change('/notes', ids, { text })
    if (await done) onClose()
  }
  return (
    <Dialog title={t(note ? 'note.change' : 'note.add')} open onClose={onClose} confirm={{ label: t('save'), disabled: text.trim() === '' }} onConfirm={() => void keep()}>
      <TextField label={t('note')} value={text} multiline maxLength={LONGEST} onChange={setText} autoFocus />
    </Dialog>
  )
}

type Shown = { row: Row; shelf: Shelf; browsing: Browsing; isStory: boolean }

export function NotesOf({ row, shelf, browsing, isStory }: Shown) {
  const t = useT()
  const { when } = useFormat()
  const { byOf, linesOf } = useSteps(shelf)
  const [known, setKnown] = useState<Known | null>(null)
  const [changing, setChanging] = useState<Remark | null>(null)
  const isWanted = row.notes > 0 || isStory
  const load = async () => {
    const next = await browsing.act.ask<Known>('get', get(`/documents/${row.id}/story`), {})
    if (next) setKnown(next)
  }
  useEffect(() => {
    if (isWanted) void load()
  }, [isWanted, JSON.stringify([row.notes, row.due, row.about, row.tags, row.own, row.sender, row.kind, row.archived])])
  if (!isWanted || known === null) return null
  const drop = async ({ id }: Remark) => {
    if (await browsing.act.run('put', put(`/notes/${id}`), { text: '' })) await load()
  }
  const close = () => {
    setChanging(null)
    void load()
  }
  return (
    <Stack gap={3}>
      {known.notes.map((note) => (
        <Stack key={note.id} gap={1}>
          <Text tone="muted" size="small">{`${t('note')} · ${when(note.made, 'datetime')}`}</Text>
          {note.text.split('\n').map((line, at) => <Text key={at}>{line}</Text>)}
          <Line gap={1}>
            <Button variant="text" onPress={() => setChanging(note)}>{t('change')}</Button>
            <Button variant="text" onPress={() => void drop(note)}>{t('delete')}</Button>
          </Line>
        </Stack>
      ))}
      {isStory ? (
        <Stack gap={2}>
          <Text tone="muted">{t('story')}</Text>
          {known.moments.map((moment, at) => (
            <Stack key={at} gap={1}>
              <Text tone="muted" size="small">{`${when(moment.made, 'datetime')} · ${byOf(moment.by)}`}</Text>
              {moment.steps.flatMap(linesOf).map((line) => <Text key={line}>{line}</Text>)}
            </Stack>
          ))}
          <Text tone="muted" size="small">{`${when(known.added, 'datetime')} · ${t('story.added')}`}</Text>
        </Stack>
      ) : null}
      {changing ? <NoteSetting ids={[row.id]} note={changing} browsing={browsing} onClose={close} /> : null}
    </Stack>
  )
}
