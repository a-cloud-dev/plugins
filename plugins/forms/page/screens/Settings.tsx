import { Button, Callout, DateField, Properties, Property, Row, Section, Stack, Switch, Text, TextField, TimeField, useAct, useEffect, useFormat, useState, useT } from '@a-cloud/ui'
import { put } from '../generated.ts'
import { People } from '../settings/People.tsx'
import { localOf, momentOf } from '../settings/when.ts'
import { Approval, Reminding, type Turnout, type Who } from '../settings/Approval.tsx'
import { FormHeader } from '../shared/FormHeader.tsx'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData, Rules, State } from '../shared/types.ts'

export type SettingsData = { frame: FrameData; rules: Rules; answered: boolean; approvers: Who[]; undecided: boolean; left: number; turnout: Turnout | null }
type Part = { rules: Rules; set: (part: Partial<Rules>) => Promise<void> }

function Moment({ label, value, otherwise, onChange }: { label: string; value: string | null; otherwise: string; onChange: (value: string | null) => void }) {
  const t = useT()
  const { day, time } = localOf(value)
  return (
    <Row gap={2} wrap>
      <DateField label={label} value={day} onChange={(next) => onChange(momentOf(next, time, otherwise))} />
      {day === '' ? null : <TimeField label={t('rules.time')} value={time} onChange={(next) => onChange(momentOf(day, next, otherwise))} />}
    </Row>
  )
}

type WordsProps = { label: string; hint: string; value: string; short?: boolean; onSave: (value: string) => void }

function Words({ label, hint, value, short = false, onSave }: WordsProps) {
  const t = useT()
  const [words, setWords] = useState(value)
  useEffect(() => setWords(value), [value])
  const change = (text: string) => setWords(short ? text.replace(/\D/g, '') : text)
  return (
    <Stack gap={2}>
      <TextField label={label} hint={hint} multiline={!short} value={words} maxLength={short ? 7 : 2000} onChange={change} />
      {words === value ? null : <Row><Button variant="outlined" onPress={() => onSave(words)}>{t('save')}</Button></Row>}
    </Stack>
  )
}

function Answering({ rules, set, answered }: Part & { answered: boolean }) {
  const t = useT()
  return (
    <Section title={t('rules.answering')}>
      <Stack gap={3}>
        <Switch label={t('rules.names')} checked={rules.names} disabled={answered} onChange={(names) => void set({ names })} />
        <Text tone="muted">{t(rules.names ? 'rules.names.on' : 'rules.names.off')}</Text>
        <Switch label={t('rules.once')} checked={rules.once} disabled={answered} onChange={(once) => void set({ once })} />
        {answered ? <Text tone="muted">{t('rules.fixed')}</Text> : null}
        <Switch label={t('rules.change')} checked={rules.change && rules.names} disabled={!rules.names} onChange={(change) => void set({ change })} />
        {rules.names ? null : <Text tone="muted">{t('rules.change.names')}</Text>}
        <Switch label={t('rules.progress')} checked={rules.progress} onChange={(progress) => void set({ progress })} />
        <Words label={t('rules.thanks')} hint={t('rules.thanks.hint')} value={rules.thanks} onSave={(thanks) => void set({ thanks })} />
      </Stack>
    </Section>
  )
}

function Quiz({ rules, set }: Part) {
  const t = useT()
  return (
    <Section title={t('quiz')}>
      <Stack gap={3}>
        <Switch label={t('quiz.on')} checked={rules.quiz} onChange={(quiz) => void set({ quiz })} />
        <Text tone="muted">{t('quiz.told')}</Text>
        {rules.quiz ? <Switch label={t('quiz.now')} checked={rules.marks_now} onChange={(marks_now) => void set({ marks_now })} /> : null}
        {rules.quiz && !rules.marks_now ? <Text tone="muted">{t(rules.names ? 'quiz.later' : 'quiz.later.nameless')}</Text> : null}
      </Stack>
    </Section>
  )
}

function Window({ rules, set }: Part) {
  const t = useT()
  const most = rules.most === null ? '' : String(rules.most)
  return (
    <Section title={t('rules.window')}>
      <Stack gap={3}>
        <Moment label={t('rules.from')} value={rules.from} otherwise="00:00" onChange={(from) => void set({ from })} />
        <Moment label={t('rules.until')} value={rules.until} otherwise="23:59" onChange={(until) => void set({ until })} />
        <Words short label={t('rules.most')} hint={t('rules.most.hint')} value={most} onSave={(text) => void set({ most: Number(text) || null })} />
        <Words label={t('rules.closed')} hint={t('rules.closed.hint')} value={rules.closed} onSave={(closed) => void set({ closed })} />
      </Stack>
    </Section>
  )
}

export function Settings({ frame, rules: kept, answered, approvers, undecided, left, turnout }: SettingsData) {
  const t = useT()
  const act = useAct()
  const { many } = useFormat()
  const [rules, setRules] = useState(kept)
  useEffect(() => setRules(kept), [kept])
  const set = async (part: Partial<Rules>) => {
    const next = { ...rules, ...part }
    setRules(next)
    if (!(await act.run('put', put(`/forms/${frame.id}/rules`), next))) setRules(kept)
  }
  const setState = (state: State) => void act.run('put', put(`/forms/${frame.id}/state`), { state })
  const isOpen = frame.state === 'open'
  return (
    <Frame title={frame.title || t('form.untitled')} at="form" act={act}>
      <FormHeader frame={frame} tab="settings" />
      <Stack gap={6}>
        <Callout tone={isOpen ? 'success' : 'info'} title={t(`state.${frame.state}`)}>
          <Stack gap={3}>
            <Text>{t(`state.${frame.state}.told`)}</Text>
            {isOpen ? <Properties><Property label={t('state.link')} to={`/f/${frame.id}`} copy={`/f/${frame.id}`}>{t('state.link.open')}</Property></Properties> : null}
            <Row><Button variant={isOpen ? 'outlined' : 'filled'} onPress={() => setState(isOpen ? 'closed' : 'open')}>{t(isOpen ? 'state.close' : 'state.start')}</Button></Row>
          </Stack>
        </Callout>
        {undecided ? <Callout tone="warning" title={t('approval.stuck')}>{t('approval.stuck.told')}</Callout> : null}
        {left > 0 ? <Callout tone="warning" title={many('approval.left', left)}>{t('approval.left.told')}</Callout> : null}
        {frame.share ? <People form={frame.id} /> : null}
        {turnout === null ? null : <Reminding frame={frame} names={rules.names} turnout={turnout} />}
        <Answering rules={rules} set={set} answered={answered} />
        <Window rules={rules} set={set} />
        <Quiz rules={rules} set={set} />
        <Approval form={frame.id} rules={rules} set={set} approvers={approvers} canShare={frame.share} act={act} />
      </Stack>
    </Frame>
  )
}
