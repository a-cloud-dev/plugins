import { Button, Dialog, FileActions, FileLink, Form, Image, MomentPicker, Row, Text, TextField, ToggleChip, useState, useT } from '@a-cloud/ui'
import { post, type Frame, type MessageView } from '../generated.ts'
import { newKey, type Act } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { isPicture, nameOf, wordsOf } from '../shared/carried.ts'
import { remindersIn } from '../shared/remind.ts'
import { Jump } from '../shared/Frame.tsx'
import { Keeping } from '../files/Keeping.tsx'
import { Sharing } from '../files/Sharing.tsx'
import { useOpen } from '../shared/closed.ts'
import { newest, titleOf } from '../shared/rooms.ts'
import { MOST_BYTES, sizeOf } from '../shared/sizes.ts'

export type Wished = { wish: 'remind' | 'forward' | 'file' | 'keep' | 'share'; message: MessageView; more: MessageView[] } | null

export function Reminding({ onChoose, onClose }: { onChoose: (at: string) => void; onClose: () => void }) {
  const t = useT()
  return <MomentPicker label={t('remind.do')} open choices={remindersIn(t)} onChoose={onChoose} onClose={onClose} />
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
        {[message, ...more].slice(0, 3).map((one) => <Text key={one.id} tone="muted" size="small">{`${one.name}: ${wordsOf(one, t).slice(0, 200)}`}</Text>)}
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

function Opened({ message, act, onClose }: { message: MessageView; act: Act; onClose: () => void }) {
  const t = useT()
  const { file } = message
  const [isKeeping, setKeeping] = useState(false)
  if (file === null) return null
  if (isKeeping) return <Keeping message={message} act={act} onClose={onClose} />
  return (
    <Dialog title={nameOf(file, t)} description={`${message.name} · ${whenOf(message.at, t('locale'))}`} open onClose={onClose}>
      {file.ready || file.node !== null ? null : <Text tone="muted">{t(file.size > MOST_BYTES ? 'write.tooLarge' : 'file.waits')}</Text>}
      {isPicture(message) && file.ready ? <Image file={`i:${file.address}`} alt={file.name} /> : null}
      {file.hidden ? <Text tone="muted">{t('file.hiddenAbout')}</Text> : null}
      {file.node !== null && !file.hidden ? <Row gap={2} wrap><FileLink label={t('file.open')} node={Number(file.node)} name={file.name} variant="filled" /><FileActions node={file.node} actions={['share', 'download']} /></Row> : null}
      <Row gap={2} wrap>
        {file.ready && file.node === null ? <FileLink label={file.size > 0 ? `${t('file.load')} · ${sizeOf(file.size, t('locale'))}` : t('file.load')} file={`d:${file.address}`} /> : null}
        {file.node === null && message.sealed === null ? <Button onPress={() => setKeeping(true)}>{t('keep.do')}</Button> : null}
      </Row>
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
  if (wish === 'keep') return <Keeping key={message.id} message={message} act={act} onClose={onClose} />
  if (wish === 'share') return message.file?.node ? <Sharing files={[{ id: message.file.node, name: message.file.name }]} onClose={onClose} /> : null
  return <Opened message={message} act={act} onClose={onClose} />
}
