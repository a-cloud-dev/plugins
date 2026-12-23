import { List, ListItem, Section, Text, useCall, useEffect, useState, useT, type Doc } from '@a-cloud/ui'
import { useAsk } from '../shared/act.ts'
import type { TemplateRow } from '../shared/types.ts'

type Loaded = { title: string; emoji: string; doc: Doc }

export function Templates({ page, space, onUse }: { page: number; space: string; onUse: (loaded: Loaded) => void }) {
  const t = useT()
  const { ask, failed } = useAsk()
  const call = useCall()
  const [templates, setTemplates] = useState<TemplateRow[]>([])
  const [lost, setLost] = useState(false)
  useEffect(() => {
    void ask<TemplateRow[]>(`/spaces/${space}/templates`, []).then(setTemplates)
  }, [space])
  const use = async (template: string) => {
    const { data } = await call('post', `/pages/${page}/start`, { template })
    if (data === undefined) setLost(true)
    else onUse(data as Loaded)
  }
  if (failed || lost) return <Text tone="danger">{t('load.failed')}</Text>
  if (templates.length === 0) return null
  return (
    <Section title={t('template.start')}>
      <List label={t('template.start')}>
        {templates.map((row) => (
          <ListItem key={row.id} title={row.title} description={row.description} leading={[{ kind: 'text', text: row.emoji || '📄' }]} onPress={() => void use(row.id)} />
        ))}
      </List>
    </Section>
  )
}
