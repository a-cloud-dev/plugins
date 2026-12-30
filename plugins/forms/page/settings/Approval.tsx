import { Access, Button, Callout, Properties, Property, Row, Section, Stack, Switch, Text, useAct, useFormat, useFound, useState, useT, type Act } from '@a-cloud/ui'
import { get, post, put } from '../generated.ts'
import type { FrameData, Rules } from '../shared/types.ts'

export type Who = { id: string; name: string; group: boolean }
export type Turnout = { answered: number | null; asked: number | null; unread: string[] }
type Set = (part: Partial<Rules>) => Promise<void>

export function Approval({ form, rules, set, approvers, canShare, act }: { form: number; rules: Rules; set: Set; approvers: Who[]; canShare: boolean; act: Act }) {
  const t = useT()
  const { ask } = useAct()
  const { found, onSearch } = useFound(async (query: string) => {
    const people = await ask<Who[]>('get', `${get('/people')}?q=${encodeURIComponent(query)}`)
    return people && { query, people: people.filter(({ group }) => !group).map(({ id, name }) => ({ id, title: name })) }
  })
  const choose = (id: string, on: boolean) => void act.run('put', put(`/forms/${form}/approvers`), { id, on })
  return (
    <Section title={t('approval')}>
      <Stack gap={3}>
        <Switch label={t('approval.on')} checked={rules.approval} disabled={!rules.names} onChange={(approval) => void set({ approval })} />
        <Text tone="muted">{t(rules.names ? 'approval.told' : 'approval.names')}</Text>
        {rules.approval && canShare ? <Access label={t('approval.who')} entries={approvers.map(({ id, name }) => ({ id, title: name || t('people.gone') }))} empty={t('approval.nobody')} {...(found ? { found } : {})} onSearch={onSearch} onAdd={({ id }) => choose(id, true)} onRemove={(id) => choose(id, false)} /> : null}
      </Stack>
    </Section>
  )
}

export function Reminding({ frame, names, turnout }: { frame: FrameData; names: boolean; turnout: Turnout }) {
  const t = useT()
  const { fill, many } = useFormat()
  const { ask, message, busy } = useAct()
  const [told, setTold] = useState<{ told: number; unread: string[] } | null>(null)
  const remind = async () => {
    const done = await ask<{ told: number; unread: string[] }>('post', post(`/forms/${frame.id}/remind`))
    if (done !== undefined) setTold(done)
  }
  const { answered, asked, unread } = turnout
  const isCounted = answered !== null && asked !== null
  return (
    <Section title={t('turnout')}>
      <Stack gap={3}>
        {isCounted ? <Properties><Property label={t('tab.answers')}>{fill('turnout.of', { answered, asked })}</Property></Properties> : null}
        {unread.length === 0 ? null : <Callout tone="warning">{fill('turnout.unread', { groups: unread.join(', ') })}</Callout>}
        {names && frame.state === 'open' && (!isCounted || answered < asked) ? <Row><Button variant="outlined" disabled={busy || told !== null} onPress={() => void remind()}>{t('remind')}</Button></Row> : null}
        {told === null ? null : <Text tone="muted">{told.told === 0 ? t('remind.nobody') : many('remind.done', told.told)}</Text>}
        {message === '' ? null : <Text tone="danger">{message}</Text>}
      </Stack>
    </Section>
  )
}
