import { Button, Dialog, Form, List, ListItem, Row, SearchField, TextField, useState, useT } from '@a-cloud/ui'
import { post, remove, type RoomLine, type ShelfLine } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { matching, titleOf } from '../shared/rooms.ts'

const MOST = 6

export function NewShelf({ room, act, onClose }: { room?: string; act: Act; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState('')
  const [problem, setProblem] = useState('')
  const create = async () => {
    const { ok, value, reason } = await act.ask<number>(post('/shelves'), { name })
    if (!ok) return setProblem(reason)
    onClose()
    if (room !== undefined && value !== undefined) await act.run(post(`/c/${room}/place`), { shelf: value, moved: true })
  }
  return (
    <Dialog title={t('shelf.new')} description={t('shelf.about')} open onClose={onClose}>
      <Form label={t('shelf.new')} onSubmit={() => void create()}>
        <TextField label={t('shelf.name')} value={name} onChange={setName} error={problem === '' ? undefined : problem} maxLength={60} required />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={name.trim() === ''}>{t('create')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function ShelfDialog({ shelf, rooms, act, onClose }: { shelf: ShelfLine; rooms: RoomLine[]; act: Act; onClose: () => void }) {
  const t = useT()
  const [typed, setTyped] = useState('')
  const inside = rooms.filter((room) => room.shelf === shelf.id)
  const offered = typed.trim() === '' ? [] : matching(rooms, typed.trim()).filter((room) => room.shelf !== shelf.id).slice(0, MOST)
  const move = (room: RoomLine, into: number | null) => {
    setTyped('')
    void act.run(post(`/c/${room.id}/place`), { shelf: into, moved: true, ...(into !== null && room.starred ? { starred: false } : {}) })
  }
  const discard = async () => {
    if (await act.drop(remove(`/shelves/${shelf.id}`), t('shelf.removed'))) onClose()
  }
  return (
    <Dialog title={shelf.name} open onClose={onClose}>
      <TextField label={t('shelf.name')} value={shelf.name} onCommit={(name) => void act.run(post(`/shelves/${shelf.id}`), { name })} maxLength={60} />
      <SearchField label={t('shelf.add')} placeholder={t('shelf.add')} value={typed} onChange={setTyped} wide />
      <List label={shelf.name} empty={t('shelf.empty')}>
        {offered.map((room) => <ListItem key={room.id} title={titleOf(room, t('room.nameless'))} trailing={[{ kind: 'icon', icon: 'plus', label: t('shelf.add') }]} onPress={() => move(room, shelf.id)} />)}
        {inside.map((room) => <ListItem key={room.id} title={titleOf(room, t('room.nameless'))} actions={[{ id: 'out', icon: 'close', label: t('shelf.out') }]} onAction={() => move(room, null)} />)}
      </List>
      <Row align="between" gap={2}>
        <Button variant="danger" onPress={() => void discard()}>{t('shelf.remove')}</Button>
        <Button variant="filled" onPress={onClose}>{t('done')}</Button>
      </Row>
    </Dialog>
  )
}
