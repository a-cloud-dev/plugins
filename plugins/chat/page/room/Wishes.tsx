import { Button, CommandPicker, DateField, Dialog, FileLink, Form, Image, RichText, Row, Text, TextField, ToggleChip, useState, useT } from '@a-cloud/ui'
import { post, type Frame, type MessageView } from '../generated.ts'
import { newKey, type Act } from '../shared/act.ts'
import { dayKey, isoAt, whenOf } from '../shared/clock.ts'
import { plainOf } from '../shared/plain.ts'
import { REMINDERS, reminderAt, type ReminderChoice } from '../shared/remind.ts'
import { Jump } from '../shared/Frame.tsx'
import { useOpen } from '../shared/closed.ts'
import { newest, titleOf } from '../shared/rooms.ts'
import { MOST_BYTES, sizeOf } from '../shared/sizes.ts'

export type Wished = { wish: 'remind' | 'forward' | 'file'; message: MessageView; more: MessageView[] } | null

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

function Forwarding({ frame, message, more, act, onClose }: { frame: Frame; message: MessageView; more: MessageView[]; act: Act; onClose: () => void }) {
  const t = useT()
  const [to, setTo] = useState<string[]>([])
  const [text, setText] = useState('')
  const [picking, setPicking] = useState(false)
  const [key] = useState(newKey)
  const { state, isOpen } = useOpen(frame)
  const rooms = newest(frame).filter((room) => !room.invited && isOpen(room))
  const chosen = rooms.filter((room) => to.includes(room.id))
  const send = async () => {
    if (await act.run(post(`/c/${message.room}/forward`), { events: [message, ...more].map((one) => one.id), to: chosen.map((room) => room.id), text, key }, t('forward.done'))) onClose()
  }
  return (
    <Dialog title={t('forward')} open onClose={onClose}>
      <Form label={t('forward')} onSubmit={() => void send()}>
        <Row gap={1} wrap>
          {chosen.map((room) => <ToggleChip key={room.id} label={`${titleOf(room, t('room.nameless'))} ×`} pressed onChange={() => setTo(to.filter((id) => id !== room.id))} />)}
          {state === 'known' ? <Button onPress={() => setPicking(true)}>{t('forward.to')}</Button> : <Text tone="muted">{t('forward.unsure')}</Text>}
        </Row>
        <TextField label={t('forward.words')} value={text} onChange={setText} />
        {[message, ...more].slice(0, 3).map((one) => <Text key={one.id} tone="muted" size="small">{`${one.name}: ${(plainOf(one.text) || (one.file?.name ?? '')).slice(0, 200)}`}</Text>)}
        {more.length > 2 ? <Text tone="muted" size="small">{t('forward.more').replace('{count}', String(more.length - 2))}</Text> : null}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={chosen.length === 0}>{t('forward')}</Button>
        </Row>
      </Form>
      <Jump rooms={rooms.filter((room) => !to.includes(room.id))} open={picking} title={t('forward.to')} onChoose={(id) => { setTo([...to, id].slice(0, 10)); setPicking(false) }} onClose={() => setPicking(false)} />
    </Dialog>
  )
}

function Opened({ message, onClose }: { message: MessageView; onClose: () => void }) {
  const t = useT()
  const { file } = message
  if (file === null) return null
  const isPicture = message.kind === 'image' || file.media_type.startsWith('image/')
  return (
    <Dialog title={file.name} description={`${message.name} · ${whenOf(message.at, t('locale'))}`} open onClose={onClose}>
      {file.ready ? null : <Text tone="muted">{t(file.size > MOST_BYTES ? 'write.tooLarge' : 'file.waits')}</Text>}
      {isPicture && file.ready ? <Image file={`i:${file.address}`} alt={file.name} /> : null}
      {file.ready ? <FileLink label={file.size > 0 ? `${t('file.load')} · ${sizeOf(file.size, t('locale'))}` : t('file.load')} file={`d:${file.address}`} /> : null}
    </Dialog>
  )
}

export function Wishes({ wished, frame, act, onClose }: { wished: Wished; frame: Frame; act: Act; onClose: () => void }) {
  const t = useT()
  if (wished === null) return null
  const { wish, message, more } = wished
  const at = `/c/${message.room}` as const
  if (wish === 'forward') return <Forwarding frame={frame} message={message} more={more} act={act} onClose={onClose} />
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
  return <Opened message={message} onClose={onClose} />
}
