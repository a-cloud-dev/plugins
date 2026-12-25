import { Button, Dialog, Form, Row, Select, Stack, TextField, ToggleChip, useState, useT } from '@a-cloud/ui'
import { post, type Status } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import { dayKey, isoAt } from '../shared/clock.ts'
import { withEmoji } from '../shared/emoji.ts'
import { PRESENCES, SIGNAL_OF } from '../shared/status.ts'

const PRESETS = [
  { id: 'meeting', emoji: '📅', until: 'hour' },
  { id: 'commuting', emoji: '🚌', until: 'half' },
  { id: 'sick', emoji: '🤒', until: 'today' },
  { id: 'holiday', emoji: '🌴', until: 'never' },
  { id: 'remote', emoji: '🏠', until: 'today' },
] as const
const TIMES = ['never', 'half', 'hour', 'four', 'today', 'week'] as const
type Time = (typeof TIMES)[number]

const MINUTES: Partial<Record<Time, number>> = { half: 30, hour: 60, four: 240 }

export function endOf(time: Time, now = Date.now()): string | null {
  if (time === 'never') return null
  const minutes = MINUTES[time]
  if (minutes !== undefined) return new Date(now + minutes * 60_000).toISOString()
  const days = time === 'today' ? 0 : (7 - new Date(now).getDay()) % 7
  return isoAt(dayKey(now + days * 86_400_000), 23, 59)
}

const SIGN = /^(\p{Extended_Pictographic}[\p{Emoji_Modifier}\u200d\ufe0f\p{Extended_Pictographic}]*)\s*/u

export function StatusDialog({ status, act, onClose }: { status: Status; act: Act; onClose: () => void }) {
  const t = useT()
  const [words, setWords] = useState([status.emoji, status.words].filter(Boolean).join(' '))
  const [presence, setPresence] = useState<string>(status.presence === 'call' || status.presence === '' ? 'available' : status.presence)
  const [time, setTime] = useState<Time>(status.words !== '' && status.until !== null ? 'today' : 'never')
  const save = async (typed: string) => {
    const text = withEmoji(typed.trim())
    const [, sign = ''] = SIGN.exec(text) ?? []
    const rest = text.replace(SIGN, '').trim()
    const emoji = sign === '' && rest !== '' ? '💬' : sign
    if (await act.run(post('/status'), { emoji, words: rest, until: text === '' ? null : endOf(time) }, t(text === '' ? 'status.cleared' : 'status.saved'))) onClose()
  }
  return (
    <Dialog title={t('status.set')} open onClose={onClose}>
      <Form label={t('status.set')} onSubmit={() => void save(words)}>
        <TextField label={t('status.words')} placeholder={t('status.example')} value={words} onChange={setWords} maxLength={100} />
        <Row gap={1} wrap>
          {PRESETS.map((preset) => {
            const text = `${preset.emoji} ${t(`status.preset.${preset.id}`)}`
            return <ToggleChip key={preset.id} label={text} pressed={words === text} onChange={() => { setWords(text); setTime(preset.until) }} />
          })}
        </Row>
        <Select label={t('status.until')} value={time} options={TIMES.map((value) => ({ value, label: t(`status.until.${value}`) }))} onChange={(value) => setTime(value as Time)} />
        <Select label={t('presence.title')} value={presence} options={PRESENCES.map((value) => ({ value, label: t(value === 'offline' ? 'presence.hide' : `presence.${value}`), signal: SIGNAL_OF[value] }))} onChange={(value) => { setPresence(value); void act.ask(post('/presence'), { presence: value }) }} />
        <Stack gap={2}>
          <Row align="end" gap={2}>
            <Button disabled={words === ''} onPress={() => void save('')}>{t('status.clear')}</Button>
            <Button type="submit" variant="filled">{t('save')}</Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
