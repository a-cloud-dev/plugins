import type { IssueNoticeView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { Page } from '@/ui/Page'
import { Item, List } from '@/ui/List'
import { cn } from '@/ui/cn'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'
import { useFormatter } from '../model/format'
import { goTo, issueUrl } from '../model/nav'
import { ClockIcon } from 'lucide-react'

export function NoticesView({ notices }: { notices: IssueNoticeView[] }) {
  const t = useProjectsT()
  const format = useFormatter()
  const open = (notice: IssueNoticeView) => {
    void projectsApi.readNotices(notice.id).then(() => goTo(issueUrl(notice.issueKey.replace(/-\d+$/, ''), notice.issueKey)))
  }
  return (
    <Page title={t('prj.nav.notifications')} actions={<Button variant="outlined" disabled={notices.every((notice) => notice.read)} onClick={() => void act(() => projectsApi.readNotices(), 'notices')}>{t('prj.notices.readAll')}</Button>}>
      {notices.length === 0 ? <Empty icon={ClockIcon} title={t('prj.notices.empty')} body={t('prj.notices.emptyBody')} /> : (
        <List label={t('prj.nav.notifications')}>
          {notices.map((notice) => (
            <Item key={notice.id} onClick={() => open(notice)} unread={!notice.read} className="min-h-14 py-2">
              <span className={cn('size-2 shrink-0 rounded-full', notice.read ? 'bg-transparent' : 'bg-primary')} />
              <span className="min-w-0 flex-1">
                <span className="block truncate">{t.by(`prj.notice.${notice.kind}`, { actor: notice.actorName ?? t('prj.deletedUser'), key: notice.issueKey })}</span>
                <span className="block truncate text-sm font-normal text-muted-foreground">{notice.issueKey} · {notice.issueSummary}</span>
              </span>
              <span className="text-xs font-normal text-muted-foreground">{format.modified(notice.createdAt)}</span>
            </Item>
          ))}
        </List>
      )}
    </Page>
  )
}
