import { AppHeader, Begin, Button, Callout, FileLink, List, ListItem, Row, Section, Select, Stack, Text, TextField, useAct, useFormat, useState, useT, useVisit, type Act } from '@a-cloud/ui'
import { MarksList, type Mark, type Marks } from '../ask/MarksList.tsx'
import { get, post, put } from '../generated.ts'
import { SIGNALS_OF, type Decision } from '../shared/decisions.ts'
import { Frame } from '../shared/Frame.tsx'
import { useWords, type Said } from '../shared/said.ts'

type Step = { name: string; word: 'yes' | 'no' | 'ask' | 'reply'; words: string; at: string }
export type ReplyData = {
  code: string
  form: number
  title: string
  name: string | null
  person: string | null
  sent_at: string | null
  changed_at: string | null
  said: Said[]
  marks: Marks | null
  state: Decision
  rev: number
  steps: Step[]
  turns: string[]
  maker: boolean
  decides: boolean
  own: boolean
  changes: boolean
  earlier: string | null
  later: string | null
}

const MOST_CHOICES = 100
const MOST_TEXT = 20_000

function Pointing({ code, marks, act }: { code: string; marks: Mark[]; act: Act }) {
  const t = useT()
  const choices = (of: number) => [{ value: '', label: t('marks.unset') }, ...Array.from({ length: Math.min(of, MOST_CHOICES) + 1 }, (_, at) => ({ value: String(at), label: String(at) }))]
  const give = (item: string, value: string) => void act.run('put', put(`/a/${code}/points`), { item, points: value === '' ? null : Number(value) })
  return (
    <Stack gap={3}>
      {marks.map(({ item, title, points, of }) => <Select key={item} label={title || t('ask.untitled')} value={points === null ? '' : String(points)} options={choices(of)} onChange={(value) => give(item, value)} />)}
    </Stack>
  )
}

function Deciding({ data, act }: { data: ReplyData; act: Act }) {
  const t = useT()
  const { when, fill } = useFormat()
  const [words, setWords] = useState('')
  const visit = useVisit()
  const { state, steps, turns, decides, own } = data
  const say = async (word: string) => {
    if (await act.run('post', post(`/a/${data.code}/say`), { word, words, rev: data.rev })) return setWords('')
    await visit('get', get(`/a/${data.code}`))
  }
  const answers = own && state === 'asked'
  const isOpen = state === 'waiting' || state === 'asked'
  const turn = turns.length === 0 ? t('decision.turn.none') : state === 'asked' ? fill('decision.turn.reply', { name: data.name || t('people.gone') }) : fill('decision.turn', { names: turns.join(', ') })
  return (
    <Section title={t('decision')} facts={[{ kind: 'chip', label: t(`decision.${state}`), signal: SIGNALS_OF[state] }]}>
      <Stack gap={3}>
        {isOpen && !(answers && turns.length > 0) ? <Text>{turn}</Text> : null}
        {steps.length === 0 ? null : (
          <List label={t('decision.steps')}>
            {steps.map(({ name, word, words: said, at }, place) => <ListItem key={place} title={fill(`step.${word}`, { name: name || t('people.gone') })} description={said} wrap meta={when(at)} />)}
          </List>
        )}
        {decides || answers ? (
          <>
            <TextField label={t(answers ? 'decision.reply' : 'decision.words')} multiline value={words} maxLength={2000} onChange={setWords} />
            <Row gap={2} wrap>
              {decides ? <Button variant="filled" disabled={act.busy} onPress={() => void say('yes')}>{t('decision.agree')}</Button> : null}
              {decides ? <Button variant="outlined" disabled={act.busy} onPress={() => void say('no')}>{t('decision.refuse')}</Button> : null}
              {decides ? <Button variant="outlined" disabled={act.busy || words.trim() === ''} onPress={() => void say('ask')}>{t('decision.ask')}</Button> : null}
              {answers ? <Button variant="filled" disabled={act.busy || words.trim() === ''} onPress={() => void say('reply')}>{t('decision.send')}</Button> : null}
            </Row>
          </>
        ) : null}
      </Stack>
    </Section>
  )
}

export function Reply(data: ReplyData) {
  const t = useT()
  const wordsOf = useWords()
  const act = useAct()
  const { when, fill } = useFormat()
  const { code, form, title, name, sent_at, changed_at, said, marks, state, maker, changes, earlier, later } = data
  const who = name === null ? fill('results.nameless', { code: code.slice(0, 4) }) : name || t('people.gone')
  const lines = said.filter(({ words }) => words !== '').map(({ kind, title: asked, words }) => `${asked || t('ask.untitled')}: ${wordsOf(kind, words)}`)
  const known = { title: `${title || t('form.untitled')}: ${who}`.slice(0, 300), text: lines.join('\n').slice(0, MOST_TEXT), about: { title: `${title || t('form.untitled')}: ${who}`.slice(0, 300), to: `/a/${code}` }, ...(data.person === null ? {} : { people: [data.person] }) }
  return (
    <Frame title={who} at={maker ? 'form' : 'fill'} act={act}>
      <AppHeader title={who} back={title || t('form.untitled')}>
        {changes ? <Button variant="outlined" to={`/f/${form}?change=${code}`}>{t('fill.change')}</Button> : null}
      </AppHeader>
      <Stack gap={6}>
        <Row gap={2} wrap>
          <Button variant="text" to={maker ? `/forms/${form}/answers?part=list` : '/for-me'}>{t(maker ? 'reply.all' : 'nav.me')}</Button>
          {earlier === null ? null : <Button variant="text" to={`/a/${earlier}`}>{t('reply.newer')}</Button>}
          {later === null ? null : <Button variant="text" to={`/a/${later}`}>{t('reply.older')}</Button>}
          {maker || data.decides ? <Begin label={t('reply.begin')} with={known} variant="text" /> : null}
        </Row>
        {sent_at === null ? null : <Text tone="muted">{changed_at === null ? when(sent_at, 'datetime') : fill('reply.changed', { sent: when(sent_at, 'datetime'), changed: when(changed_at, 'datetime') })}</Text>}
        {state === '' ? null : <Deciding data={data} act={act} />}
        {said.length === 0 ? <Callout>{t('reply.empty')}</Callout> : (
          <Stack gap={4}>
            {said.map(({ item, kind, title: asked, words, files }) => (
              <Stack key={item} gap={1}>
                <Text tone="muted">{asked || t('ask.untitled')}</Text>
                {files.length === 0 ? <Text>{wordsOf(kind, words)}</Text> : files.map(([key, own]) => <FileLink key={key} file={key} label={own} name={own} variant="text" />)}
              </Stack>
            ))}
          </Stack>
        )}
        {marks === null ? null : <Section title={t('marks')}><MarksList marks={marks} /></Section>}
        {marks !== null && maker ? <Section title={t('marks.give')} hint={t('marks.give.hint')}><Pointing code={code} marks={marks.marks} act={act} /></Section> : null}
      </Stack>
    </Frame>
  )
}
