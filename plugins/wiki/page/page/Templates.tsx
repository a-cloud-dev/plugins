import { Button, Form, List, ListItem, Row, SearchField, Section, Select, Stack, Tag, Text, TextField, ToggleChip, useEffect, useState, useT, type Doc } from '@a-cloud/ui'
import { useAsk } from '../shared/act.ts'
import type { TemplateRow } from '../shared/types.ts'
import { Reader } from './Reader.tsx'
import { useWrite } from '../shared/visits.ts'

type Loaded = { title: string; emoji: string; doc: Doc; labels: string[]; gaps: { name: string; choices: string[] }[] }
type Values = { [name: string]: string }
type Props = { page: number; space: string; onUse: () => void }

const GROUPS = ['meetings', 'planning', 'decisions', 'guides', 'own', 'all']

export function offered(templates: TemplateRow[], group: string, query: string): TemplateRow[] {
  const words = query.trim().toLowerCase()
  if (words === '') return templates.filter((row) => row.group === group)
  return templates.filter((row) => `${row.title} ${row.description}`.toLowerCase().includes(words))
}

function Preview({ row, space, onUse }: { row: TemplateRow; space: string; onUse: (values: Values) => void }) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [shown, setShown] = useState<Loaded | null>(null)
  const [values, setValues] = useState<Values>({})
  useEffect(() => {
    void ask<Loaded | null>(`/spaces/${space}/templates/${row.id}?language=${t('locale')}`, null).then(setShown)
  }, [row.id])
  if (failed) return <Text tone="danger">{t('load.failed')}</Text>
  return (
    <Section title={row.title} hint={t('template.preview')}>
      <Form onSubmit={() => onUse(values)}>
        <Stack gap={3}>
          {(shown?.gaps ?? []).map(({ name, choices }) => {
            const field = { label: name, value: values[name] ?? '', onChange: (value: string) => setValues({ ...values, [name]: value }) }
            if (choices.length === 0) return <TextField key={name} maxLength={200} {...field} />
            return <Select key={name} options={[{ value: '', label: t('template.choose') }, ...choices.map((value) => ({ value, label: value }))]} {...field} />
          })}
          <Row gap={2} wrap>
            <Button type="submit" variant="filled">
              {t('template.use')}
            </Button>
            {(shown?.labels ?? []).map((label) => (
              <Tag key={label} label={label} />
            ))}
          </Row>
        </Stack>
      </Form>
      <Reader label={row.title} doc={shown?.doc ?? null} />
    </Section>
  )
}

export function Templates({ page, space, onUse }: Props) {
  const t = useT()
  const { ask, failed } = useAsk()
  const visit = useWrite()
  const [templates, setTemplates] = useState<TemplateRow[]>([])
  const [group, setGroup] = useState('meetings')
  const [query, setQuery] = useState('')
  const [picked, setPicked] = useState('')
  const [failure, setFailure] = useState<string | undefined>()
  useEffect(() => {
    void ask<TemplateRow[]>(`/spaces/${space}/templates?language=${t('locale')}`, []).then(setTemplates)
  }, [space])
  const use = async (template: string, values: Values) => {
    const errors = await visit('post', `/pages/${page}/start`, { template, values, language: t('locale') })
    const [reason] = Object.values(errors)
    setFailure(reason)
    if (reason === undefined) onUse()
  }
  if (failed || failure !== undefined) return <Text tone="danger">{failure ?? t('load.failed')}</Text>
  if (templates.length === 0) return null
  const rows = offered(templates, group, query)
  const chosen = rows.find((row) => row.id === picked) ?? rows[0]
  const searching = query.trim() !== ''
  const groups = GROUPS.filter((one) => templates.some((row) => row.group === one))
  return (
    <Section title={t('template.start')}>
      <Stack columns={2} gap={4}>
        <Stack gap={3}>
          <SearchField label={t('template.search')} placeholder={t('template.search')} value={query} onChange={setQuery} />
          <Row gap={1} wrap>
            {groups.map((one) => (
              <ToggleChip
                key={one}
                label={t(`template.group.${one}`)}
                pressed={!searching && one === group}
                onChange={() => {
                  setQuery('')
                  setGroup(one)
                }}
              />
            ))}
          </Row>
          <List label={t('template.start')} empty={t('template.none')}>
            {rows.map((row) => (
              <ListItem key={row.id} title={row.title} description={row.description} leading={[{ kind: 'text', text: row.emoji || '📄' }]} selected={row.id === chosen?.id} onPress={() => setPicked(row.id)} />
            ))}
          </List>
        </Stack>
        {chosen ? <Preview key={chosen.id} row={chosen} space={space} onUse={(values) => void use(chosen.id, values)} /> : null}
      </Stack>
    </Section>
  )
}
