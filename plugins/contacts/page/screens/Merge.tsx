import { Button, Callout, Empty, List, ListItem, Row, Section, Text, useT, useVisit } from '@a-cloud/ui'
import { MergeResult } from '../parts/MergeResult.tsx'
import { Pager } from '../parts/Pager.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { count, fill, short } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import { face } from '../shared/people.ts'
import type { FrameData, Group } from '../shared/types.ts'

type MergeData = { frame: FrameData; suggestions: { groups: Group[]; total: number; sure: number; page: number; pages: number; dismissed: boolean } }

const idsOf = (group: Group): number[] => group.members.map((member) => member.id)

function Suggestion({ group, act, books }: { group: Group; act: Act; books: boolean }) {
  const t = useT()
  const visit = useVisit()
  const ids = idsOf(group)
  const title = `${t(`merge.by.${group.reason}`)}: ${short(group.members[0]?.name ?? '', 200) || t('nameless')}`
  return (
    <Section title={title}>
      {group.sure ? null : <Callout tone="warning"><Text>{t('merge.unsure')}</Text></Callout>}
      <List label={title}>
        {group.members.map((member) => (
          <ListItem
            key={member.id}
            title={short(member.name) || t('nameless')}
            description={[member.company, member.email, member.phone].filter((part) => part !== '').map((part) => short(part, 150)).join(' · ') || undefined}
            meta={books ? member.book : undefined}
            leading={[face(member.id, member.photo, member.name)]}
            to={`/c/${member.id}`}
          />
        ))}
      </List>
      <MergeResult fields={group.result} />
      <Row gap={2} align="end" wrap>
        <Button variant="text" disabled={act.busy} onPress={() => void act.run('post', '/merge/dismiss', { ids })}>
          {t('merge.not')}
        </Button>
        <Button onPress={() => void visit('get', withQuery('/merge/chosen', { ids: ids.join(',') }))}>{t('merge.choose')}</Button>
        <Button variant={group.sure ? 'filled' : 'outlined'} disabled={act.busy} onPress={() => void act.run('post', '/merge', { ids })}>
          {t('merge')}
        </Button>
      </Row>
    </Section>
  )
}

export function Merge({ frame, suggestions }: MergeData) {
  const t = useT()
  const visit = useVisit()
  const act = useAct()
  const { groups, total, sure, page, pages } = suggestions
  const here = withQuery('/merge', { page })
  const nothing = total === 0
  const all =
    sure > 1 ? (
      <Button disabled={act.busy} onPress={() => void act.run('post', '/merge/all', {})}>
        {fill(t('merge.all'), { n: count(t, sure) })}
      </Button>
    ) : null
  return (
    <Frame title={t('nav.merge')} frame={frame} at="merge" act={act} here={here} actions={all} readable>
      {total > 1 ? <Text tone="muted">{sure > 1 && sure < total ? fill(t('merge.hint.some'), { n: count(t, sure) }) : t('merge.hint')}</Text> : null}
      {nothing ? (
        <Empty icon="copy" title={t('merge.none')} body={t('merge.none.body')}>
          {suggestions.dismissed ? (
            <Button variant="text" onPress={() => void act.run('delete', '/merge/dismiss')}>
              {t('merge.again')}
            </Button>
          ) : null}
        </Empty>
      ) : null}
      {groups.map((group) => (
        <Suggestion key={idsOf(group).join()} group={group} act={act} books={frame.books.length > 1} />
      ))}
      <Pager events={{ page, pages }} onGo={(to) => void visit('get', withQuery('/merge', { page: to }))} />
    </Frame>
  )
}
