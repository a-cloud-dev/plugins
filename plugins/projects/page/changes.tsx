import { List } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
import { ListItem } from './fitting.tsx'
import { together, told } from './issue-comments.tsx'
import { dateTime, useText } from './model.ts'
import type { OverviewData } from './types.ts'

const MOST_CHANGES = 8

export function Changes({ label, changes }: { label: string; changes: OverviewData['changes'] }) {
  const t = useText()
  const keys = [...new Set(changes.map(({ key }) => key))]
  const groups = keys.flatMap((key) => {
    const own = changes.filter((entry) => entry.key === key)
    return together(own.map(({ change }) => change)).map((group) => ({ key, summary: own[0]!.summary, group }))
  })
  const latest = groups.sort((a, b) => b.group[0]!.at - a.group[0]!.at || b.group[0]!.id - a.group[0]!.id).slice(0, MOST_CHANGES)
  return (
    <List label={label} empty={t('prj.summary.nothing')}>
      {latest.map(({ key, summary, group }) => {
        const { id, actorName, at } = group[0]!
        const name = actorName ?? t('prj.deletedUser')
        const lines = group.map((change) => told(change, t)).reverse()
        return <ListItem key={id} title={`${key} ${summary}`.slice(0, 500)} leading={[{ kind: 'avatar', name }]} description={`${name} ${lines.join(', ')}`.slice(0, 500)} meta={dateTime(at, t)} to={issueAddress(key.slice(0, key.lastIndexOf('-')), key)} />
      })}
    </List>
  )
}
