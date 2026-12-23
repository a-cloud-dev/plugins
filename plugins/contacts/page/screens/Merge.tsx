import { AppHeader, Button, Empty, List, ListItem, Row, Section, useT, useVisit } from '@a-cloud/ui'
import { MergeResult } from '../parts/MergeResult.tsx'
import { Pager } from '../parts/Pager.tsx'
import { Bar } from '../shared/Bar.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { count, fill } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import type { FrameData, Group } from '../shared/types.ts'

export type MergeData = { frame: FrameData; suggestions: { groups: Group[]; total: number; page: number; pages: number } }

export function Merge({ frame, suggestions }: MergeData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const { groups, total, page, pages } = suggestions
  const here = withQuery('/merge', { page })
  const idsOf = (group: Group) => group.members.map((member) => member.id)
  const nothing = !frame.loading && total === 0
  return (
    <Frame title={t('nav.merge')} frame={frame} at="merge" act={act} here={here} readable>
      <AppHeader title={t('nav.merge')}>
        <Bar>
          {total > 1 ? (
            <Button disabled={act.busy} onPress={() => void act.run('post', '/merge/all')}>
              {fill(t('merge.all'), { n: count(t, total) })}
            </Button>
          ) : null}
        </Bar>
      </AppHeader>
      {nothing ? (
        <Empty icon="copy" title={t('merge.none')} body={t('merge.none.body')}>
          <Button variant="text" onPress={() => void act.run('delete', '/merge/dismiss')}>
            {t('merge.again')}
          </Button>
        </Empty>
      ) : null}
      {groups.map((group) => (
        <Section key={idsOf(group).join()} title={t(`merge.by.${group.reason}`)}>
          <List label={t(`merge.by.${group.reason}`)}>
            {group.members.map((member) => (
              <ListItem
                key={member.id}
                title={member.name || t('nameless')}
                description={[member.company, member.email, member.phone].filter((part) => part !== '').join(' · ') || undefined}
                meta={frame.books.length > 1 ? member.book : undefined}
                leading={[{ kind: 'avatar', name: member.name.slice(0, 100) || '?' }]}
                to={`/c/${member.id}`}
              />
            ))}
          </List>
          <MergeResult fields={group.result} />
          <Row gap={2} align="end" wrap>
            <Button variant="text" disabled={act.busy} onPress={() => void act.run('post', '/merge/dismiss', { ids: idsOf(group) })}>
              {t('merge.not')}
            </Button>
            <Button onPress={() => void visit('get', withQuery('/merge/chosen', { ids: idsOf(group).join(',') }))}>{t('merge.choose')}</Button>
            <Button variant="filled" disabled={act.busy} onPress={() => void act.run('post', '/merge', { ids: idsOf(group) })}>
              {t('merge')}
            </Button>
          </Row>
        </Section>
      ))}
      <Pager path="/merge" events={{ page, pages }} />
    </Frame>
  )
}
