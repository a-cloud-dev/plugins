import { Access, Callout, Section, Stack, Switch, Text, useAct, useEffect, useFound, useState, useT } from '@a-cloud/ui'
import { get, put } from '../generated.ts'

type Role = 'fill' | 'view' | 'answers' | 'edit' | 'both'
type Who = { id: string; name: string; group: boolean }
type Entry = { who: Who; role: Role }
type Shared = { wide: boolean; fill: Entry[]; team: Entry[] }

const ROLES: Role[] = ['view', 'answers', 'edit', 'both']
const MOST_SHOWN = 200

export function People({ form }: { form: number }) {
  const t = useT()
  const { ask, message } = useAct()
  const [shared, setShared] = useState<Shared | null>(null)
  const keep = async (asked: Promise<Shared | undefined>) => {
    const answer = await asked
    if (answer) setShared(answer)
  }
  useEffect(() => void keep(ask<Shared>('get', get(`/forms/${form}/people`))), [form])
  const { found, onSearch } = useFound(async (query: string) => {
    const people = await ask<Who[]>('get', `${get(`/forms/${form}/people/find`)}?q=${encodeURIComponent(query)}`)
    return people && { query, people: people.map(({ id, name, group }) => ({ id, title: name, group })) }
  })
  const give = (id: string, role: string | null, team: boolean) => void keep(ask<Shared>('put', put(`/forms/${form}/people`), { id, role, team }))
  if (shared === null) return message === '' ? null : <Callout tone="danger">{message}</Callout>
  const shown = (entries: Entry[], hasRoles: boolean) => entries.slice(0, MOST_SHOWN).map(({ who, role }) => ({ id: who.id, title: who.name || t('people.gone'), group: who.group, ...(hasRoles ? { role } : {}) }))
  const search = { onSearch, ...(found ? { found } : {}) }
  return (
    <>
      {message === '' ? null : <Callout tone="danger">{message}</Callout>}
      <Section title={t('people.fill')}>
        <Stack gap={3}>
          <Switch label={t('people.wide')} checked={shared.wide} onChange={(wide) => void keep(ask<Shared>('put', put(`/forms/${form}/wide`), { wide }))} />
          {shared.wide ? <Text tone="muted">{t('people.wide.told')}</Text> : <Access entries={shown(shared.fill, false)} total={shared.fill.length} empty={t('people.fill.empty')} {...search} onAdd={({ id }) => give(id, 'fill', false)} onRemove={(id) => give(id, null, false)} />}
        </Stack>
      </Section>
      <Section title={t('people.team')}>
        <Access roles={ROLES.map((value) => ({ value, label: t(`role.${value}`) }))} first="edit" entries={shown(shared.team, true)} total={shared.team.length} empty={t('people.team.empty')} {...search} onAdd={({ id, role }) => give(id, role ?? 'edit', true)} onRole={({ id, role }) => give(id, role, true)} onRemove={(id) => give(id, null, true)} />
      </Section>
    </>
  )
}
