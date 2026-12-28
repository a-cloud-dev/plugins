import { Empty, List, ListItem, PeopleField, Row, Section, Stack, Tabs, ToggleChip, useT, useVisit, type Person as Chip } from '@a-cloud/ui'
import { chipOf, keyOf, partyOf, useParties, whoOf } from '../dialogs/parties.ts'
import type { Act } from '../shared/act.ts'
import { fill, named, when } from '../shared/format.ts'
import type { Person, Recent } from '../shared/types.ts'

const MOST_SHOWN = 100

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
  const search = useParties(chipOf, { persons: true, without: [keyOf({ kind: 'user', id: me })] })
  const chips = people.slice(0, MOST_SHOWN).map((person) => chipOf(whoOf({ kind: 'user', ...person })))
  const follow = (chip: Chip, on: boolean) => void act.run('put', `/following/${partyOf(chip).id}`, { on }, fill(t(`follow.${on ? 'on' : 'off'}`), { name: chip.title }))
  const change = (next: Chip[]) => {
    const added = next.find((one) => !one.typed && !chips.some((chip) => chip.id === one.id))
    const gone = chips.find((chip) => !next.some((one) => one.id === chip.id))
    if (added) follow(added, true)
    else if (gone) follow(gone, false)
  }
  return <PeopleField label={t('follow.add')} value={chips} suggestedOnly {...(search.found ? { found: search.found } : {})} {...(search.failed ? { error: t('load.failed') } : {})} onSearch={search.onSearch} onChange={change} />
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
