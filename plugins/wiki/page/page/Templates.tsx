import { Button, Form, List, ListItem, RichText, Row, SearchField, Section, Select, Stack, Tag, Text, TextField, ToggleChip, useCall, useEffect, useState, useT, type Doc } from '@a-cloud/ui'
import { useAsk } from '../shared/act.ts'
import { reading } from '../shared/reading.ts'
import type { TemplateRow } from '../shared/types.ts'

type Loaded = { title: string; emoji: string; doc: Doc; labels: string[]; gaps: { name: string; choices: string[] }[] }
type Values = { [name: string]: string }
type Props = { page: number; space: string; onUse: (loaded: Loaded) => void }

const GROUPS = ['meetings', 'planning', 'decisions', 'guides', 'own']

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
  const parts = reading(shown?.doc ?? null).filter((part) => part.kind === 'text')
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
      {parts.map((part, at) => (
        <RichText key={at} label={row.title} value={part.doc} readOnly />
      ))}
    </Section>
  )
}

export function Templates({ page, space, onUse }: Props) {
  const t = useT()
  const { ask, failed } = useAsk()
  const call = useCall()
  const [templates, setTemplates] = useState<TemplateRow[]>([])
  const [group, setGroup] = useState('meetings')
  const [query, setQuery] = useState('')
  const [picked, setPicked] = useState('')
  const [lost, setLost] = useState(false)
  useEffect(() => {
    void ask<TemplateRow[]>(`/spaces/${space}/templates?language=${t('locale')}`, []).then(setTemplates)
  }, [space])
  const use = async (template: string, values: Values) => {
    const { data } = await call('post', `/pages/${page}/start`, { template, values, language: t('locale') })
    if (data === undefined) setLost(true)
    else onUse(data as Loaded)
  }
  if (failed || lost) return <Text tone="danger">{t('load.failed')}</Text>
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
