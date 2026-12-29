import { Row, Section, Select, Spacer, Stack, Text } from '@a-cloud/ui'
import { useText } from './model.ts'

const LEVELS = ['0', '1', '2'] as const

export type Kind = { name: string; level: number }
export type DateOrder = '' | 'day' | 'month'

export const isOrder = (value: string): value is DateOrder => ['', 'day', 'month'].includes(value)

export function ImportDates({ example, order, disabled, onChange }: { example: string; order: DateOrder; disabled: boolean; onChange: (order: DateOrder) => void }) {
  const t = useText()
  if (example === '') return null
  const options = [{ value: '', label: t('prj.import.choosePlease') }, { value: 'day', label: t('prj.import.dayFirst') }, { value: 'month', label: t('prj.import.monthFirst') }]
  const label = t('prj.import.dates', { example })
  return (
    <Section title={label} hint={t('prj.import.datesHint')}>
      <Select label={t('prj.import.order')} disabled={disabled} value={order} options={options} onChange={(value) => isOrder(value) && onChange(value)} />
    </Section>
  )
}

export function ImportTypes({ types, disabled, onChange }: { types: Kind[]; disabled: boolean; onChange: (types: Kind[]) => void }) {
  const t = useText()
  if (types.length === 0) return null
  const options = LEVELS.map((level) => ({ value: level, label: t(`prj.level.${level}`) }))
  const change = (name: string, level: string) => onChange(types.map((type) => (type.name === name ? { name, level: Number(level) } : type)))
  return (
    <Section title={t('prj.import.types')} hint={t('prj.import.typesHint')}>
      <Stack gap={3}>
        {types.map(({ name, level }) => (
          <Row key={name} gap={2}>
            <Text>{name}</Text>
            <Spacer />
            <Select compact label={name} disabled={disabled} value={String(level)} options={options} onChange={(chosen) => change(name, chosen)} />
          </Row>
        ))}
      </Stack>
    </Section>
  )
}
