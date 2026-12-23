import { Button, Callout, FileField, Form, Hotkey, IconButton, Menu, Row, Spacer, Stack, Text, TextField, ToggleChip, Checkbox, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { post, type Quote, type RoomLine } from '../generated.ts'
import { newKey, type Act, type Outcome } from '../shared/act.ts'
import { whenOf } from '../shared/clock.ts'
import { QUICK, withEmoji } from '../shared/emoji.ts'
import { readReminder } from '../shared/remind.ts'
import { needsPick, suggestions } from '../shared/suggest.ts'

const TYPING_MS = 4000
const DRAFT_MS = 1200

export type Pending = { key: string; text: string; failed: string; thread: string | null; quote: string | null }
type Props = {
  room: RoomLine
  thread: string | null
  draft: string
  people: string[]
  channels: string[]
  act: Act
  quote: Quote | null
  onQuote: (quote: Quote | null) => void
  onSend: (pending: Pending) => void
  onSettle: (key: string, failed: string | null) => void
  onLocal: (command: 'status' | 'shortcuts') => void
  placeholder: string
}

function useBeats(room: string, thread: string | null, act: Act, saved: string) {
  const typed = useRef(0)
  const draft = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const kept = useRef(saved)
  const typing = (on: boolean) => {
    const now = Date.now()
    if (on ? now - typed.current < TYPING_MS : typed.current === 0) return
    typed.current = on ? now : 0
    void act.ask(post(`/c/${room}/typing`), { on })
  }
  const keep = (text: string) => {
    clearTimeout(draft.current)
    draft.current = setTimeout(() => {
      if (kept.current === text) return
      kept.current = text
      void act.ask(post(`/c/${room}/draft`), { thread, text })
    }, DRAFT_MS)
  }
  const stop = () => {
    clearTimeout(draft.current)
    kept.current = ''
    typed.current = 0
  }
  return { typing, keep, stop }
}

function useWriting({ room, thread, draft, act, quote, onQuote, onSend, onSettle, onLocal }: Props) {
  const t = useT()
  const [text, setText] = useState(draft)
  const [files, setFiles] = useState<string[]>([])
  const [attaching, setAttaching] = useState(false)
  const [everywhere, setEverywhere] = useState(false)
  const beats = useBeats(room.id, thread, act, draft)
  const write = (next: string) => {
    setText(next)
    if (next !== '' && !next.startsWith('/')) beats.typing(true)
    beats.keep(next)
  }
  const clear = () => {
    beats.stop()
    setText('')
    setFiles([])
    setAttaching(false)
    setEverywhere(false)
    onQuote(null)
  }
  const local = (said: string): boolean => {
    const [, name = '', rest = ''] = /^\/(remind|search|status|shortcuts)\b\s*([\s\S]*)$/i.exec(said) ?? []
    if (name === '') return false
    if (name === 'remind') {
      const reminder = readReminder(rest)
      if (!reminder) {
        act.say(t('remind.how'))
        return true
      }
      void act.run(post('/reminders'), { ...reminder, key: newKey() }, t('remind.set').replace('{when}', whenOf(reminder.at, t('locale'))))
    } else if (name === 'search') act.go(`/search?query=${encodeURIComponent(rest)}`)
    else onLocal(name === 'status' ? 'status' : 'shortcuts')
    clear()
    return true
  }
  const send = async () => {
    const said = withEmoji(text.trim())
    if ((said === '' && files.length === 0) || (files.length === 0 && local(said))) return
    const pending = { key: newKey(), text: said, failed: '', thread, quote: quote?.event ?? null }
    const isCommand = said.startsWith('/')
    if (!isCommand) onSend(pending)
    const before = text
    clear()
    const { ok, value, reason } = await act.ask<Outcome>(post(`/c/${room.id}/say`), { text: said, thread, quote: pending.quote, everywhere, key: pending.key }, files)
    if (!ok && isCommand) setText(before)
    if (!isCommand) onSettle(pending.key, ok ? null : reason)
    else if (!ok) act.say(reason)
    if (value?.note) act.say(t(value.note))
    if (value?.go) act.go(value.go)
  }
  return { text, write, files, setFiles, attaching, setAttaching, everywhere, setEverywhere, send }
}

export function Composer(props: Props) {
  const t = useT()
  const { room, thread, people, channels, quote, onQuote, placeholder } = props
  const writing = useWriting(props)
  const { text, write, send } = writing
  const [long, setLong] = useState(props.draft.includes('\n'))
  const [turn, setTurn] = useState(0)
  const offered = suggestions(text, { people, channels, hint: (name) => t(`command.${name}`) })
  const submit = () => {
    const pick = needsPick(text, offered)
    if (pick) return write(pick.next)
    void send()
    setLong(false)
    setTurn(turn + 1)
  }
  useEffect(() => {
    if (quote) setTurn((before) => before + 1)
  }, [quote?.event])
  return (
    <Stack gap={2}>
      {quote ? (
        <Row gap={2}>
          <Text tone="muted" size="small">{`${t('quote.to')} ${quote.name}: ${quote.words}`}</Text>
          <IconButton icon="close" label={t('quote.drop')} onPress={() => onQuote(null)} />
        </Row>
      ) : null}
      {offered.length > 0 ? (
        <Row gap={1} wrap>
          {offered.map((one, at) => <ToggleChip key={one.id} label={one.hint === '' ? one.label : `${one.label}  ${one.hint}`} pressed={at === 0} onChange={() => write(one.next)} />)}
        </Row>
      ) : null}
      <Form label={placeholder} onSubmit={submit}>
        <TextField key={`${long}-${turn}`} label={placeholder} placeholder={t(long ? 'write.long' : 'write.hint')} value={text} onChange={write} multiline={long} autoFocus maxLength={20_000} />
        {writing.attaching ? <FileField label={t('write.files')} multiple onChange={(chosen) => writing.setFiles(chosen.map((file) => file.id))} /> : null}
        {thread ? <Checkbox label={t('write.everywhere')} checked={writing.everywhere} onChange={writing.setEverywhere} /> : null}
        <Row gap={1} align="between">
          <IconButton icon="paperclip" label={t('write.attach')} pressed={writing.attaching} onPress={() => writing.setAttaching(!writing.attaching)} />
          <Menu label={t('write.emoji')} icon="star" items={QUICK.map((sign) => ({ id: sign, label: sign }))} onChoose={(sign) => write(`${text}${sign} `)} />
          <IconButton icon="list" label={t('write.lines')} pressed={long} onPress={() => setLong(!long)} />
          <Spacer />
          <Button type="submit" variant="filled" disabled={text.trim() === '' && writing.files.length === 0}>{t('write.send')}</Button>
        </Row>
      </Form>
      {thread ? null : <Hotkey keys="mod+enter" label={t('keys.sendLong')} onPress={submit} />}
      {thread ? null : <Hotkey keys="m" label={t('keys.write')} onPress={() => setTurn(turn + 1)} />}
      {room.encrypted ? <Callout tone="info">{t('room.encrypted')}</Callout> : null}
    </Stack>
  )
}
