import { Button, List, ListItem, RichText, Row, Section, Text, useCall, useEffect, useState, useT, type Doc } from '@a-cloud/ui'
import { useAsk } from '../shared/act.ts'
import { reading } from '../shared/reading.ts'
import type { TemplateRow } from '../shared/types.ts'

type Loaded = { title: string; emoji: string; doc: Doc }
type Props = { page: number; space: string; onUse: (loaded: Loaded) => void }

function Preview({ row, space, onUse }: { row: TemplateRow; space: string; onUse: () => void }) {
  const t = useT()
  const { ask, failed } = useAsk()
  const [shown, setShown] = useState<Loaded | null>(null)
  useEffect(() => {
    void ask<Loaded | null>(`/spaces/${space}/templates/${row.id}?language=${t('locale')}`, null).then(setShown)
  }, [row.id])
  if (failed) return <Text tone="danger">{t('load.failed')}</Text>
  const parts = reading(shown?.doc ?? null).filter((part) => part.kind === 'text')
  return (
    <Section title={row.title} hint={t('template.preview')}>
      <Row>
        <Button variant="filled" onPress={onUse}>
          {t('template.use')}
        </Button>
      </Row>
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
  const [shown, setShown] = useState('')
  const [lost, setLost] = useState(false)
  useEffect(() => {
    void ask<TemplateRow[]>(`/spaces/${space}/templates?language=${t('locale')}`, []).then(setTemplates)
  }, [space])
  const use = async (template: string) => {
    const { data } = await call('post', `/pages/${page}/start`, { template, language: t('locale') })
    if (data === undefined) setLost(true)
    else onUse(data as Loaded)
  }
  if (failed || lost) return <Text tone="danger">{t('load.failed')}</Text>
  if (templates.length === 0) return null
  const at = templates.findIndex((row) => row.id === shown) + 1
  const list = (rows: TemplateRow[]) =>
    rows.length === 0 ? null : (
      <List label={t('template.start')}>
        {rows.map((row) => (
          <ListItem
            key={row.id}
            title={row.title}
            description={row.description}
            leading={[{ kind: 'text', text: row.emoji || '📄' }]}
            selected={row.id === shown}
            actions={[{ id: 'use', icon: 'check', label: t('template.use') }]}
            onAction={() => void use(row.id)}
            onPress={() => setShown((now) => (now === row.id ? '' : row.id))}
          />
        ))}
      </List>
    )
  const chosen = templates[at - 1]
  return (
    <Section title={t('template.start')}>
      {chosen ? list(templates.slice(0, at)) : null}
      {chosen ? <Preview key={chosen.id} row={chosen} space={space} onUse={() => void use(chosen.id)} /> : null}
      {list(templates.slice(at))}
    </Section>
  )
}
