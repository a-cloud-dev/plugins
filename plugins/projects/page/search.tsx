import { AppHeader, Empty, Stack, Text, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { IssueTable } from './issue-table.tsx'
import { DEFAULT_COLUMNS, filled } from './list-columns.ts'
import { useText } from './model.ts'
import { paging } from './pager.tsx'
import { QueryBar } from './query-bar.tsx'
import { Shell } from './shell.tsx'
import type { Found, Frame, Names } from './types.ts'

export function Search({ frame, names, found }: { frame: Frame; names: Names; found: Found }) {
  const t = useText()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const back = listAddress('/search', { q: found.q, offset: found.offset })
  const saved = frame.filters.find((filter) => filter.query === found.q)
  return (
    <Shell frame={frame} title={saved?.name ?? t('prj.nav.search')} active={saved ? `filter${saved.id}` : 'search'} back={back} creating={creating} onCreating={setCreating}>
      <AppHeader title={saved?.name ?? t('prj.nav.search')} />
      <Stack gap={3}>
        <QueryBar path="/search" found={found} filters={frame.filters} />
        {found.q === '' ? <Text tone="muted">{t('prj.query.help')}</Text> : null}
        {found.page.issues.length === 0 && found.error === null ? <Empty icon="search" title={t('prj.list.empty')} body={t('prj.list.emptyBody')} /> : null}
        {found.page.issues.length > 0 ? <IssueTable label={t('prj.nav.search')} issues={found.page.issues} names={names} columns={filled(DEFAULT_COLUMNS, found.page.issues)} {...paging(found, (offset) => void visit('get', listAddress('/search', { q: found.q, offset })))} /> : null}
      </Stack>
    </Shell>
  )
}
