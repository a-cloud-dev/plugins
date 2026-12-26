import { Row, Section, Select, Spacer, Stack, Text } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { Person } from './types.ts'

type Given = Record<string, string>

export const chosenPeople = (given: Given) => Object.entries(given).filter(([, id]) => id !== '').map(([name, id]) => ({ name, id }))

export function ImportPeople({ strangers, people, given, disabled, onChange }: { strangers: string[]; people: Person[]; given: Given; disabled: boolean; onChange: (given: Given) => void }) {
  const t = useText()
  if (strangers.length === 0) return null
  const options = [{ value: '', label: t('prj.import.ignore') }, ...people.map(({ id, name }) => ({ value: id, label: name }))]
  return (
    <Section title={t('prj.import.people')} hint={t('prj.import.peopleHint')}>
      <Stack gap={3}>
        {strangers.map((name) => (
          <Row key={name} gap={2}>
            <Text>{name}</Text>
            <Spacer />
            <Select compact label={name} disabled={disabled} value={given[name] ?? ''} options={options} onChange={(id) => onChange({ ...given, [name]: id })} />
          </Row>
        ))}
      </Stack>
    </Section>
  )
}
