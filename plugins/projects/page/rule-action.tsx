import { IconButton, Row, Select, Stack, TextField } from '@a-cloud/ui'
import { useText } from './model.ts'
import { GIVEN, RuleGiven } from './rule-given.tsx'
import { RuleWeb } from './rule-web.tsx'
import { ACTIONS, ALONE, choicesOf, firstOf, isDays, PLAIN } from './rules.ts'
import type { Config, Person, RuleAction } from './types.ts'

const LONG = ['comment', 'describe']
const TALL = [...LONG, 'web', 'create']
export const WORDS = ['key', 'summary', 'description', 'project', 'status', 'type', 'priority', 'assignee', 'reporter', 'initiator', 'start', 'due', 'points', 'labels', 'components', 'versions', 'resolution', 'sprint', 'parent', 'today', 'rule'].map((word) => `{${word}}`).join(', ')
export const WORDS_ALONE = ['project', 'sprint', 'version', 'goal', 'initiator', 'today', 'rule'].map((word) => `{${word}}`).join(', ')
export const COMPUTED_ALONE = ['{today+7}', '{count: statusCategory != Done}', '{issues: due < startOfDay()}'].join(', ')
export const COMPUTED = ['{today+7}', '{count: parent = {key}}', '{issues: parent = {key} ORDER BY due}', '{= {points} * 2}'].join(', ')

export type Known = { config: Config; people: Person[]; servers: string[] }

export function ActionRow({ action, config, people, servers, alone = false, kinds = alone ? ALONE : ACTIONS, onChange, onDrop }: Known & { kinds?: readonly string[]; alone?: boolean; action: RuleAction; onChange: (action: RuleAction) => void; onDrop?: () => void }) {
  const t = useText()
  const choices = choicesOf(action.kind, config, people, t, alone)
  const pick = (kind: string) => onChange({ kind, argument: firstOf(kind, choicesOf(kind, config, people, t, alone), config) })
  const type = (argument: string) => onChange({ ...action, argument })
  const which = <Select compact label={t('prj.rule.action')} value={action.kind} options={kinds.map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} onChange={pick} />
  const drop = onDrop ? <IconButton icon="trash" label={`${t('prj.delete')}: ${t(`prj.rule.${action.kind}`)}`} onPress={onDrop} /> : null
  const part = action.kind === 'web' ? <RuleWeb argument={action.argument} servers={servers} onChange={type} /> : GIVEN.includes(action.kind) ? (
    <RuleGiven kind={action.kind} argument={action.argument} config={config} people={people} alone={alone} onChange={type} />
  ) : PLAIN.includes(action.kind) ? null : choices ? (
    <Select compact label={t('prj.rule.argument')} value={action.argument} options={choices} onChange={type} />
  ) : (
    <TextField label={t(isDays(action.kind) ? 'prj.rule.dueDays' : 'prj.rule.argument')} multiline={LONG.includes(action.kind)} maxLength={1000} value={action.argument} onChange={type} />
  )
  if (TALL.includes(action.kind)) {
    return (
      <Stack gap={2}>
        <Row gap={2}>
          {which}
          {drop}
        </Row>
        {part}
      </Stack>
    )
  }
  return (
    <Row gap={2} wrap>
      {which}
      {part}
      {drop}
    </Row>
  )
}
