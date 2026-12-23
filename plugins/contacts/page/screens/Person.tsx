import { AppHeader, Avatar, Button, Callout, Hotkey, IconButton, Image, Menu, MultiSelectField, Row, Section, Stack, StatusChip, Text, TextField, useState, useT, useVisit } from '@a-cloud/ui'
import { More, Reach } from '../parts/Details.tsx'
import { PersonHistory } from '../parts/PersonHistory.tsx'
import { Confirm } from '../shared/Confirm.tsx'
import { Bar } from '../shared/Bar.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import { role } from '../shared/people.ts'
import { canWrite, type Fields, type FrameData, type Person as Shown } from '../shared/types.ts'

export type PersonData = { frame: FrameData; person: Shown }

const titleOf = (fields: Fields, nameless: string): string => fields.name || fields.company || fields.emails[0]?.value || fields.phones[0]?.value || nameless

function Head({ person, title }: { person: Shown; title: string }) {
  const t = useT()
  return (
    <Row gap={3} align="start">
      {person.photo ? <Image file="photo" alt={fill(t('photo.of'), { name: title })} /> : <Avatar name={title.slice(0, 100)} />}
      <Stack gap={1}>
        <Text size="large">{title}</Text>
        {role(person.fields) === '' ? null : <Text tone="muted">{role(person.fields)}</Text>}
        {person.can_write ? null : <StatusChip label={t('readonly')} />}
      </Stack>
    </Row>
  )
}

function Tools({ frame, person, act, onHistory, onDelete }: PersonData & { act: Act; onHistory: () => void; onDelete: () => void }) {
  const t = useT()
  const visit = useVisit()
  const ids = [person.id]
  const targets = frame.books.filter((book) => canWrite(book) && book.id !== person.book)
  const carry = async (book: string, copy: boolean) => {
    if (await act.quiet('post', '/move', { ids, book, copy })) copy ? act.say(t('copied')) : await visit('get', '/')
  }
  const choose = (item: string) => {
    const [action = '', book = ''] = item.split(':', 2)
    if (action === 'history') onHistory()
    else if (action === 'delete') onDelete()
    else if (action === 'export') void visit('get', withQuery('/export', { ids: String(person.id), format: 'vcard' }))
    else if (action !== 'link') void carry(book, action === 'copy')
  }
  const moves = targets.flatMap((book) => [...(person.can_write ? [{ id: `move:${book.id}`, label: fill(t('move.to'), { book: book.name }) }] : []), { id: `copy:${book.id}`, label: fill(t('copy.to'), { book: book.name }) }])
  return (
    <>
      {person.can_write ? <IconButton icon="star" label={t(person.fields.starred ? 'unstar' : 'star')} pressed={person.fields.starred} onPress={() => void act.run('put', '/star', { ids, on: !person.fields.starred })} /> : null}
      {person.can_write ? (
        <Button variant="filled" onPress={() => void visit('get', `/c/${person.id}/edit`)}>
          {t('edit')}
        </Button>
      ) : null}
      <Menu
        label={t('more')}
        icon="more"
        items={[
          { id: 'history', label: t('nav.history'), icon: 'clock' },
          { id: 'export', label: t('export.vcard'), icon: 'download' },
          { id: 'link', label: t('link.copy'), icon: 'link', copy: `/c/${person.id}` },
          ...moves,
          ...(person.can_write ? [{ id: 'delete', label: t('delete'), icon: 'trash' as const, danger: true, separator: true }] : []),
        ]}
        onChoose={choose}
      />
    </>
  )
}

function Own({ frame, person, act }: PersonData & { act: Act }) {
  const t = useT()
  const { fields } = person
  const names = [...new Set([...frame.labels.map((label) => label.name), ...fields.labels])]
  const save = (patch: Partial<Fields>) => void act.run('put', `/c/${person.id}`, { patch, version: person.version })
  if (!person.can_write)
    return (
      <>
        {fields.labels.length === 0 ? null : (
          <Row gap={1} wrap>
            {fields.labels.map((label) => (
              <StatusChip key={label} label={label.slice(0, 100)} />
            ))}
          </Row>
        )}
        {fields.notes === '' ? null : (
          <Section title={t('field.notes')}>
            <Text>{fields.notes}</Text>
          </Section>
        )}
      </>
    )
  return (
    <>
      {names.length === 0 ? null : <MultiSelectField label={t('nav.labels')} values={fields.labels.slice(0, 100)} options={names.slice(0, 500).map((name) => ({ value: name, label: name }))} onChange={(labels) => save({ labels })} />}
      <TextField label={t('field.notes')} multiline value={fields.notes} onCommit={(notes) => (notes === fields.notes ? undefined : save({ notes }))} />
    </>
  )
}

export function Person({ frame, person }: PersonData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [opened, open] = useState<'history' | 'delete' | null>(null)
  const title = titleOf(person.fields, t('nameless')).slice(0, 400)
  const remove = async () => {
    if (await act.quiet('post', '/delete', { ids: [person.id] })) await visit('get', '/')
  }
  return (
    <Frame title={title} frame={frame} at="person" act={act} here={`/c/${person.id}`} readable>
      <AppHeader title={title}>
        <Bar>
          <Tools frame={frame} person={person} act={act} onHistory={() => open(opened === 'history' ? null : 'history')} onDelete={() => open('delete')} />
        </Bar>
      </AppHeader>
      {opened === 'delete' ? <Confirm question={fill(t('delete.sure.name'), { name: title })} action={t('delete')} busy={act.busy} onConfirm={() => void remove()} onCancel={() => open(null)} /> : null}
      {person.damaged ? <Callout tone="warning">
          <Text>{t('damaged')}</Text>
        </Callout> : null}
      <Head person={person} title={title} />
      <Reach fields={person.fields} />
      <More fields={person.fields} />
      <Own frame={frame} person={person} act={act} />
      {frame.books.length > 1 ? (
        <Text tone="muted" size="small">
          {fill(t('person.book'), { book: person.book_name })}
        </Text>
      ) : null}
      {opened === 'history' ? <PersonHistory id={person.id} version={person.version} act={act} onClose={() => open(null)} /> : null}
      {person.can_write ? <Hotkey keys="e" label={t('edit')} onPress={() => void visit('get', `/c/${person.id}/edit`)} /> : null}
      {person.can_write ? <Hotkey keys="s" label={t('star')} onPress={() => void act.run('put', '/star', { ids: [person.id], on: !person.fields.starred })} /> : null}
      <Hotkey keys="escape" label={t('back')} onPress={() => (opened === null ? void visit('get', '/') : open(null))} />
    </Frame>
  )
}
