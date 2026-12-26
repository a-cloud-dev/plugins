import { Empty, List, ListItem, Row, Section, Stack, Tabs, ToggleChip, useT, useVisit } from '@a-cloud/ui'
import { PeoplePicker } from '../dialogs/PeoplePicker.tsx'
import type { Act } from '../shared/act.ts'
import { fill, named, when } from '../shared/format.ts'
import type { Party, Person, Recent } from '../shared/types.ts'

type Props = { show: string; pages: Recent[]; followed: Person[]; me: string; daily: boolean; act: Act }

function Entry({ page, isNews }: { page: Recent; isNews: boolean }) {
  const t = useT()
  const label = page.seen === null ? 'home.fresh' : 'home.changed'
  return (
    <ListItem
      title={named(page.emoji, page.title || t('untitled'))}
      description={[page.editor, page.space, page.summary].filter(Boolean).join(' · ')}
      meta={when(t, page.at)}
      oneLine
      strong={isNews}
      leading={[{ kind: 'avatar', name: page.editor ?? '' }]}
      trailing={isNews ? [{ kind: 'chip', label: t(label), signal: page.seen === null ? 'green' : 'blue', hideOnNarrow: true }] : undefined}
      to={page.seen === null ? `/pages/${page.id}` : `/pages/${page.id}/history?from=${page.seen}&to=${page.version}`}
    />
  )
}

function Followed({ people, me, act }: { people: Person[]; me: string; act: Act }) {
  const t = useT()
  const parties: Party[] = people.map((person) => ({ kind: 'user', ...person }))
  const follow = (person: Person, on: boolean) => void act.run('put', `/following/${person.id}`, { on }, fill(t(`follow.${on ? 'on' : 'off'}`), { name: person.name }))
  return (
    <Stack gap={2}>
      {people.length === 0 ? null : (
        <Row gap={2} wrap>
          {people.map((person) => (
            <ToggleChip key={person.id} label={person.name} pressed onChange={() => follow(person, false)} />
          ))}
        </Row>
      )}
      <PeoplePicker label={t('follow.add')} without={[...parties, { kind: 'user', id: me, name: '' }]} persons onPick={(party) => follow(party, true)} />
    </Stack>
  )
}

export function Feed({ show, pages, followed, me, daily, act }: Props) {
  const t = useT()
  const visit = useVisit()
  const tabs = ['news', 'following', 'popular'].map((id) => ({ id, label: t(`feed.${id}`) }))
  const choose = (id: string) => void visit('get', id === 'news' ? '/' : `/?show=${id}`, undefined, { only: ['show', 'feed', 'followed'] })
  return (
    <Section title={t('feed')}>
      <Stack gap={3}>
        <Tabs label={t('feed')} items={tabs} active={show} onChange={choose} />
        {show === 'news' ? (
          <Row>
            <ToggleChip label={t('daily')} pressed={daily} onChange={(on) => void act.run('put', '/daily', { on }, t(on ? 'daily.on' : 'daily.off'))} />
          </Row>
        ) : null}
        {show === 'following' ? <Followed people={followed} me={me} act={act} /> : null}
        {pages.length === 0 ? (
          <Empty title={t(`feed.empty.${show}`)} />
        ) : (
          <List label={t(`feed.${show}`)}>
            {pages.map((page) => (
              <Entry key={page.id} page={page} isNews={show === 'news'} />
            ))}
          </List>
        )}
      </Stack>
    </Section>
  )
}
