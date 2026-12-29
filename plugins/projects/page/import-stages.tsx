import { Row, Section, Select, Spacer, Stack, Text } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { Status } from './types.ts'

const NEW = 'new'

export type Stage = { name: string; status: number }
export type Sent = Record<string, string>

const sentTo = ({ name, status }: Stage, sent: Sent, adding: boolean) => {
  const chosen = sent[name] ?? NEW
  return chosen === NEW && !adding ? String(status) : chosen
}

export const chosenStages = (stages: Stage[], sent: Sent, adding: boolean): Stage[] =>
  stages.map((stage) => ({ name: stage.name, to: sentTo(stage, sent, adding) })).filter(({ to }) => to !== NEW).map(({ name, to }) => ({ name, status: Number(to) }))

type ImportStagesProps = { stages: Stage[]; statuses: Status[]; sent: Sent; adding: boolean; disabled: boolean; onChange: (sent: Sent) => void }

export function ImportStages({ stages, statuses, sent, adding, disabled, onChange }: ImportStagesProps) {
  const t = useText()
  if (stages.length === 0) return null
  const held = statuses.map(({ id, name }) => ({ value: String(id), label: name }))
  const options = adding ? [{ value: NEW, label: t('prj.import.asNew') }, ...held] : held
  return (
    <Section title={t('prj.import.stages')} hint={t('prj.import.stagesHint')}>
      <Stack gap={3}>
        {stages.map((stage) => (
          <Row key={stage.name} gap={2}>
            <Text>{stage.name}</Text>
            <Spacer />
            <Select compact label={stage.name} disabled={disabled} value={sentTo(stage, sent, adding)} options={options} onChange={(to) => onChange({ ...sent, [stage.name]: to })} />
          </Row>
        ))}
      </Stack>
    </Section>
  )
}
