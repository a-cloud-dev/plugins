import { Button, Callout, Empty, List, ListItem, Row, Stack, Text, useState, useT, useVisit } from '@a-cloud/ui'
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

const MOST_NAMES = 4

type SuggestionProps = { group: Group; act: Act; books: boolean; isOpen: boolean; onOpen: () => void }

function Suggestion({ group, act, books, isOpen, onOpen }: SuggestionProps) {
  const t = useT()
  const ids = idsOf(group)
  const names = [...new Set(group.members.map((member) => short(member.name, 80) || t('nameless')))]
  const reason = fill(t(`merge.by.${group.reason}`), { value: short(group.shared, 150) })
  const first = group.members[0]
  return (
    <ListItem
      title={names.slice(0, MOST_NAMES).join(', ')}
      description={group.sure ? reason : `${t('merge.differs')} · ${reason}`}
      leading={first ? [face(first.id, first.photo, first.name)] : undefined}
      actions={[
        { id: 'merge', icon: 'copy', label: t('merge'), text: t('merge'), disabled: act.busy },
        { id: 'not', icon: 'close', label: t('merge.not'), disabled: act.busy },
      ]}
      onAction={(action) => void act.run('post', action === 'merge' ? '/merge' : '/merge/dismiss', { ids })}
      onPress={onOpen}
      below={isOpen ? <Outcome group={group} books={books} /> : undefined}
    />
  )
}

function Outcome({ group, books }: { group: Group; books: boolean }) {
  const t = useT()
  const visit = useVisit()
  return (
    <Stack gap={3}>
      {group.sure ? null : <Callout tone="warning"><Text>{t('merge.unsure')}</Text></Callout>}
      {group.members.map((member) => (
        <Text key={member.id}>{[member.name || t('nameless'), member.company, member.email, member.phone, books ? member.book : ''].filter((part) => part !== '').map((part) => short(part, 150)).join(' · ')}</Text>
      ))}
      <MergeResult fields={group.result} />
      <Row>
        <Button onPress={() => void visit('get', withQuery('/merge/chosen', { ids: idsOf(group).join(',') }))}>{t('merge.choose')}</Button>
      </Row>
    </Stack>
  )
}

export function Merge({ frame, suggestions }: MergeData) {
  const t = useT()
  const visit = useVisit()
  const act = useAct()
  const [opened, open] = useState('')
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
      {nothing ? null : (
        <List label={t('nav.merge')}>
          {groups.map((group) => {
            const key = idsOf(group).join()
            return <Suggestion key={key} group={group} act={act} books={frame.books.length > 1} isOpen={opened === key} onOpen={() => open(opened === key ? '' : key)} />
          })}
        </List>
      )}
      <Pager events={{ page, pages }} onGo={(to) => void visit('get', withQuery('/merge', { page: to }))} />
    </Frame>
  )
}
