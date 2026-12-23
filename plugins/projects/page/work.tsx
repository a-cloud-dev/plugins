import { AppHeader, Button, Empty, IconButton, Section, useState } from '@a-cloud/ui'
import type { IssueRequest } from './create-issue.tsx'
import { get } from './generated.ts'
import { filled } from './list-columns.ts'
import { IssueTable } from './issue-table.tsx'
import { useText } from './model.ts'
import { Notices } from './notices.tsx'
import { Shell } from './shell.tsx'
import type { Frame, IssueRow, Names } from './types.ts'

const SHOWN = ['priority', 'type', 'key', 'due', 'status']

export function YourWork({ frame, work, names }: { frame: Frame; work: { assigned: IssueRow[]; recent: IssueRow[] }; names: Names }) {
  const t = useText()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [choosing, setChoosing] = useState(false)
  const isIdle = work.assigned.length === 0 && work.recent.length === 0
  return (
    <Shell frame={frame} title={t('prj.nav.work')} active="work" back={get('/')} creating={creating} onCreating={setCreating}>
      <AppHeader title={t('prj.nav.work')}>
        <IconButton icon="bell" label={t('prj.notices.title')} onPress={() => setChoosing(true)} />
      </AppHeader>
      {choosing ? <Notices frame={frame} onClose={() => setChoosing(false)} /> : null}
      {isIdle ? (
        <Empty icon="inbox" title={t('prj.work.empty')} body={t('prj.work.emptyBody')}>
          <Button variant="filled" onPress={() => setCreating({})}>{t('prj.issue.create')}</Button>
        </Empty>
      ) : (
        <>
          <Section title={t('prj.work.assigned')} hint={String(work.assigned.length)}>
            <IssueTable label={t('prj.work.assigned')} issues={work.assigned} names={names} columns={filled(SHOWN, work.assigned)} empty={t('prj.work.noneAssigned')} />
          </Section>
          {work.recent.length > 0 ? (
            <Section title={t('prj.work.recent')}>
              <IssueTable label={t('prj.work.recent')} issues={work.recent} names={names} columns={filled([...SHOWN, 'assignee'], work.recent)} />
            </Section>
          ) : null}
        </>
      )}
    </Shell>
  )
}
