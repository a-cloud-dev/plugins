import { Avatar, Button, Callout, Empty, Hotkey, IconButton, Menu, Row, Stack, Text, useNarrow, useState, useFormat, useT, useVisit } from '@a-cloud/ui'
import { FromDirectory } from '../parts/Colleagues.tsx'
import { More, Reach, Ways } from '../parts/Details.tsx'
import { Numbers } from '../parts/Numbers.tsx'
import { Labels, Notes } from '../parts/Own.tsx'
import { PersonHistory } from '../parts/PersonHistory.tsx'
import { Confirm } from '../shared/Confirm.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { short } from '../shared/format.ts'
import { lastList, withQuery } from '../shared/paths.ts'
import { role } from '../shared/people.ts'
import { bookTitle, canWrite, type Colleague, type Fields, type FrameData, type Person as Shown } from '../shared/types.ts'

type PersonData = { frame: FrameData; person: Shown }

const titleOf = (fields: Fields, nameless: string): string => fields.name || fields.company || fields.emails[0]?.value || fields.phones[0]?.value || nameless

type HeadProps = PersonData & { title: string; act: Act }

function Star({ person, act }: { person: Shown; act: Act }) {
  const t = useT()
  const { starred } = person.fields
  return person.can_write ? <IconButton icon="star" label={t(starred ? 'unstar' : 'star')} pressed={starred} onPress={() => void act.set('/star', { ids: [person.id], on: !starred })} /> : null
}

function Head({ frame, person, title, act }: HeadProps) {
  const { fill } = useFormat()
  const isNarrow = useNarrow()
  return (
    <Row gap={3} align="start">
      <Avatar name={short(title, 100)} size="large" file={person.photo ? 'photo' : undefined} label={person.photo ? short(fill('photo.of', { name: title }), 100) : undefined} />
      <Stack gap={2}>
        {role(person.fields) === '' ? null : <Text tone="muted">{role(person.fields)}</Text>}
        <Labels frame={frame} person={person} act={act} />
      </Stack>
      {isNarrow ? <Star person={person} act={act} /> : null}
    </Row>
  )
}

function Tools({ frame, person, act, onHistory, onDelete }: PersonData & { act: Act; onHistory: () => void; onDelete: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const isNarrow = useNarrow()
  const visit = useVisit()
  const ids = [person.id]
  const targets = frame.books.filter((book) => canWrite(book) && book.id !== person.book)
  const carry = async (book: string, copy: boolean) => {
    if (await act.quiet('post', '/move', { ids, book, copy })) copy ? act.say(t('copied')) : await visit('get', lastList())
  }
  const choose = (item: string) => {
    const [action = '', book = ''] = item.split(':', 2)
    if (action === 'history') onHistory()
    else if (action === 'delete') onDelete()
    else if (action === 'hide') void act.set('/hidden', { ids, on: !person.hidden }, t(person.hidden ? 'shown.done' : 'hidden.done'))
    else if (action === 'print') void visit('get', withQuery('/print', { ids: String(person.id) }))
    else if (action === 'export') void act.go('/export', { ids: [person.id], format: 'vcard' })
    else if (action !== 'link') void carry(book, action === 'copy')
  }
  const moves = targets.flatMap((book) => [...(person.can_write ? [{ id: `move:${book.id}`, label: fill('move.to', { book: book.name }) }] : []), { id: `copy:${book.id}`, label: fill('copy.to', { book: book.name }) }])
  return (
    <>
      {isNarrow ? null : <Star person={person} act={act} />}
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
          { id: 'print', label: t('print'), icon: 'print' },
          { id: 'link', label: t('link.copy'), icon: 'link', copy: person.reference },
          ...moves,
          { id: 'hide', label: t(person.hidden ? 'list.show' : 'list.hide') },
          ...(person.can_write ? [{ id: 'delete', label: t('delete'), icon: 'trash' as const, danger: true, separator: true }] : []),
        ]}
        onChoose={choose}
      />
    </>
  )
}

function Gone({ frame }: { frame: FrameData }) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  return (
    <Frame title={t('gone')} above={{ label: t('nav.all'), to: lastList() }} frame={frame} at="person" act={act} here={lastList()} quiet>
      <Empty icon="people" title={t('gone')} body={t('gone.text')}>
        <Button onPress={() => void visit('get', lastList())}>{t('gone.back')}</Button>
      </Empty>
    </Frame>
  )
}

export function Person({ frame, person, colleague }: { frame: FrameData; person: Shown | null; colleague: Colleague | null }) {
  return person ? <Open frame={frame} person={person} colleague={colleague} /> : <Gone frame={frame} />
}

function Open({ frame, person, colleague }: PersonData & { colleague: Colleague | null }) {
  const t = useT()
  const { fill } = useFormat()
  const act = useAct()
  const visit = useVisit()
  const [opened, open] = useState<'history' | 'delete' | null>(null)
  const title = short(titleOf(person.fields, t('nameless')))
  const book = frame.books.find((one) => one.id === person.book)
  const remove = async () => {
    if (await act.quiet('post', '/delete', { ids: [person.id] })) await visit('get', lastList())
  }
  const actions = <Tools frame={frame} person={person} act={act} onHistory={() => open(opened === 'history' ? null : 'history')} onDelete={() => open('delete')} />
  return (
    <Frame title={title} above={{ label: t('nav.all'), to: lastList() }} frame={frame} at="person" act={act} here={`/c/${person.id}`} actions={actions} readable>
      {opened === 'delete' ? <Confirm question={fill('delete.sure.name', { name: title })} action={t('delete')} busy={act.busy} onConfirm={() => void remove()} onCancel={() => open(null)} /> : null}
      {person.damaged ? <Callout tone="warning">
          <Text>{t('damaged')}</Text>
        </Callout> : null}
      <Head frame={frame} person={person} title={title} act={act} />
      <Ways fields={person.fields} />
      <FromDirectory people={colleague ? [colleague] : []} />
      <Reach fields={person.fields} />
      <More fields={person.fields} />
      <Notes key={person.id} person={person} act={act} />
      {person.fields.emails.length > 0 ? <Numbers id={person.id} act={act} /> : null}
      {frame.books.length > 1 ? (
        <Text tone="muted" size="small">
          {fill('person.book', { book: book ? bookTitle(book) : person.book_name })}
        </Text>
      ) : null}
      {opened === 'history' ? <PersonHistory id={person.id} version={person.version} act={act} onClose={() => open(null)} /> : null}
      {person.can_write ? <Hotkey keys="e" label={t('edit')} onPress={() => void visit('get', `/c/${person.id}/edit`)} /> : null}
      {person.can_write ? <Hotkey keys="s" label={t('star')} onPress={() => void act.set('/star', { ids: [person.id], on: !person.fields.starred })} /> : null}
      <Hotkey keys="escape" label={t('back')} onPress={() => (opened === null ? void visit('get', lastList()) : open(null))} />
    </Frame>
  )
}
