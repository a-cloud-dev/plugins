import { Button, CommandPicker, DateField, Dialog, Form, Row, Text, TextField, ToggleChip, useState, useT } from '@a-cloud/ui'
import { post, type Frame, type MessageView } from '../generated.ts'
import { newKey, type Act } from '../shared/act.ts'
import { dayKey, isoAt, whenOf } from '../shared/clock.ts'
import { EMOJI } from '../shared/emoji.ts'
import { REMINDERS, reminderAt, type ReminderChoice } from '../shared/remind.ts'
import { Jump } from '../shared/Frame.tsx'
import { newest, titleOf } from '../shared/rooms.ts'
import type { Wish } from './Message.tsx'

export type Wished = { wish: Wish; message: MessageView } | null

function OwnTime({ onChoose, onClose }: { onChoose: (at: string) => void; onClose: () => void }) {
  const t = useT()
  const [day, setDay] = useState(dayKey(Date.now() + 86_400_000))
  const [time, setTime] = useState('09:00')
  const [, hours, minutes] = /^(\d{1,2}):(\d{2})$/.exec(time.trim()) ?? []
  const isTime = hours !== undefined && Number(hours) < 24 && Number(minutes) < 60
  return (
    <Dialog title={t('remind.do')} open onClose={onClose}>
      <Form label={t('remind.do')} onSubmit={() => (isTime && day !== '' ? onChoose(isoAt(day, Number(hours), Number(minutes))) : undefined)}>
        <DateField label={t('remind.day')} value={day} min={dayKey(Date.now())} onChange={setDay} />
        <TextField label={t('remind.time')} value={time} onChange={setTime} error={isTime ? undefined : t('remind.badTime')} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={!isTime || day === ''}>{t('remind.do')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function Reminding({ onChoose, onClose }: { onChoose: (at: string) => void; onClose: () => void }) {
  const t = useT()
  const [own, setOwn] = useState(false)
  if (own) return <OwnTime onChoose={onChoose} onClose={onClose} />
  const options = [...REMINDERS.map((id) => ({ id, label: `${t(`remind.${id}`)} · ${whenOf(reminderAt(id), t('locale'))}` })), { id: 'own', label: t('remind.own') }]
  return <CommandPicker label={t('remind.do')} placeholder={t('remind.do')} open options={options} onChoose={(id) => (id === 'own' ? setOwn(true) : onChoose(reminderAt(id as ReminderChoice)))} onClose={() => (own ? undefined : onClose())} />
}

function Forwarding({ frame, message, act, onClose }: { frame: Frame; message: MessageView; act: Act; onClose: () => void }) {
  const t = useT()
  const [to, setTo] = useState<string[]>([])
  const [text, setText] = useState('')
  const [picking, setPicking] = useState(false)
  const [key] = useState(newKey)
  const rooms = newest(frame).filter((room) => !room.encrypted && !room.invited)
  const send = async () => {
    if (await act.run(post(`/c/${message.room}/forward`), { event: message.id, to, text, key }, t('forward.done'))) onClose()
  }
  return (
    <Dialog title={t('forward')} open onClose={onClose}>
      <Form label={t('forward')} onSubmit={() => void send()}>
        <Row gap={1} wrap>
          {rooms.filter((room) => to.includes(room.id)).map((room) => <ToggleChip key={room.id} label={`${titleOf(room, t('room.nameless'))} ×`} pressed onChange={() => setTo(to.filter((id) => id !== room.id))} />)}
          <Button onPress={() => setPicking(true)}>{t('forward.to')}</Button>
        </Row>
        <TextField label={t('forward.words')} value={text} onChange={setText} />
        <Text tone="muted" size="small">{`${message.name}: ${message.text.slice(0, 200)}`}</Text>
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={to.length === 0}>{t('forward')}</Button>
        </Row>
      </Form>
      <Jump rooms={rooms.filter((room) => !to.includes(room.id))} open={picking} title={t('forward.to')} onChoose={(id) => { setTo([...to, id].slice(0, 10)); setPicking(false) }} onClose={() => setPicking(false)} />
    </Dialog>
  )
}

export function Wishes({ wished, frame, act, onClose }: { wished: Wished; frame: Frame; act: Act; onClose: () => void }) {
  const t = useT()
  if (wished === null) return null
  const { wish, message } = wished
  const at = `/c/${message.room}` as const
  if (wish === 'forward') return <Forwarding frame={frame} message={message} act={act} onClose={onClose} />
  if (wish === 'remind') {
    return (
      <Reminding
        onClose={onClose}
        onChoose={(time) => {
          onClose()
          void act.run(post(`${at}/remind`), { event: message.id, at: time }, t('remind.set').replace('{when}', whenOf(time, t('locale'))))
        }}
      />
    )
  }
  if (wish === 'emoji') {
    const options = EMOJI.map(({ sign, names }) => ({ id: sign, label: `${sign} ${names.join(' ')}` }))
    return (
      <CommandPicker
        label={t('react.more')}
        placeholder={t('react.find')}
        open
        options={options}
        onClose={onClose}
        onChoose={(reaction) => {
          onClose()
          void act.run(post(`${at}/react`), { event: message.id, reaction, key: newKey() })
        }}
      />
    )
  }
  if (wish !== 'delete') return null
  const discard = async () => {
    if (await act.run(post(`${at}/remove`), { event: message.id, key: newKey() })) onClose()
  }
  return (
    <Dialog title={t('delete.title')} description={t('delete.about')} open onClose={onClose}>
      <Text tone="muted">{message.text.slice(0, 300)}</Text>
      <Row align="end" gap={2}>
        <Button onPress={onClose}>{t('cancel')}</Button>
        <Button variant="danger" onPress={() => void discard()}>{t('message.delete')}</Button>
      </Row>
    </Dialog>
  )
}
