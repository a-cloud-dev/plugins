import { Dialog, Select, Stack, Text, TextField, useEffect, useState, useT, type Act, type Json, type useSurface } from '@a-cloud/ui'
import { post, put, remove, type Left, type Voting } from '../generated.ts'

type Surface = ReturnType<typeof useSurface>
type Asked = { [key: string]: Json }
type Props = { file: string; votings: readonly Voting[]; clock: Left | null; surface: Surface; isReady: boolean; act: Act }

const EACH = [1, 2, 3, 4, 5, 6, 8, 10]
const textsOf = (data: Json | undefined): string[] => (Array.isArray(data) ? data.filter((one) => typeof one === 'string') : [])

export function useMeeting({ file, votings, clock, surface, isReady, act }: Props) {
  const t = useT()
  const [isAsking, setAsking] = useState(false)
  const [hidden, setHidden] = useState(0)
  const [first] = votings
  useEffect(() => {
    if (isReady) surface.send('voting', first && first.id !== hidden ? first : null)
  }, [isReady, first, hidden])
  useEffect(() => {
    if (isReady) surface.send('clock', clock)
  }, [isReady, clock])
  const time = (left: Json | undefined, runs: boolean) => void act.run('put', put(`/edit/${file}/clock`), { left, runs })
  const begin = (asked: Asked) => {
    const things = textsOf(asked.things)
    if (things.length === 0) return act.say(t('voting.none'))
    void act.run('post', post(`/edit/${file}/votings`), { question: asked.question, each: asked.each, things })
  }
  const hear = (type: string, data: Asked, raw: Json): boolean => {
    if (type === 'begin') begin(data)
    else if (type === 'vote') void act.run('put', put(`/votings/${Number(data.id)}/vote`), { thing: data.thing, count: data.count })
    else if (type === 'end') void act.run('post', post(`/votings/${Number(raw)}/end`))
    else if (type === 'hide') setHidden(first?.id ?? 0)
    else if (type === 'time' && raw === null) void act.run('delete', remove(`/edit/${file}/clock`))
    else if (type === 'time') time(data.left, data.runs === true)
    else return false
    return true
  }
  const work = (what: string) => (what === 'voting' ? setAsking(true) : time(Number(what.split(' ')[1]) * 60, true))
  return { hear, work, isAsking, leave: () => setAsking(false), ask: (asked: Asked) => (setAsking(false), surface.send('ask', asked)) }
}

export function VotingDialog({ meeting }: { meeting: ReturnType<typeof useMeeting> }) {
  const t = useT()
  const [question, setQuestion] = useState('')
  const [each, setEach] = useState('3')
  const [on, setOn] = useState('all')
  return (
    <Dialog title={t('work.voting')} open={meeting.isAsking} confirm={{ label: t('voting.begin') }} onConfirm={() => meeting.ask({ question, each: Number(each), chosen: on === 'chosen' })} onClose={meeting.leave}>
      <Stack gap={4}>
        <TextField label={t('voting.question')} value={question} maxLength={200} onChange={setQuestion} />
        <Select label={t('voting.each')} value={each} options={EACH.map((count) => ({ value: String(count), label: String(count) }))} onChange={setEach} />
        <Select label={t('voting.on')} value={on} options={[{ value: 'all', label: t('voting.all') }, { value: 'chosen', label: t('voting.chosen') }]} onChange={setOn} />
        <Text tone="muted">{t('voting.hint')}</Text>
      </Stack>
    </Dialog>
  )
}
