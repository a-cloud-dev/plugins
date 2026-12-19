import { Head } from '@inertiajs/react'
import { useFormat, useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { ListSection } from '@/ui/ListSection'
import { Page } from '@/ui/Page'
import type { WikiNode, WikiSpaceView, WikiTrashEntry } from '@/types/api'
import { send } from '../data/api'
import { ArrowLeftIcon, Trash2Icon } from 'lucide-react'

type Props = { space: WikiSpaceView; trashed: WikiTrashEntry[]; archived: WikiTrashEntry[]; tree: WikiNode[] }

export function TrashScreen({ space, trashed, archived }: Props) {
  const t = useT()
  return (
    <Page
      title={t('wiki.space.trash')}
     
      actions={
        <Button variant="text" icon={ArrowLeftIcon} href={space.homePageId ? `/wiki/pages/${space.homePageId}` : '/wiki'}>
          {space.name}
        </Button>
      }
    >
      <Head title={t('wiki.space.trash')} />
      {trashed.length === 0 && archived.length === 0 ? <Empty icon={Trash2Icon} title={t('wiki.trash.empty')} body={t('wiki.trash.empty.body')} /> : null}
      {trashed.length > 0 ? (
        <ListSection title={t('wiki.trash.trashed')}>
          <Rows entries={trashed} purge />
        </ListSection>
      ) : null}
      {archived.length > 0 ? (
        <ListSection title={t('wiki.trash.archived')}>
          <Rows entries={archived} purge={false} />
        </ListSection>
      ) : null}
    </Page>
  )
}

function Rows({ entries, purge }: { entries: readonly WikiTrashEntry[]; purge: boolean }) {
  const t = useT()
  const format = useFormat()
  return (
    <ul className="m-0 list-none p-0">
      {entries.map((entry) => (
        <li key={entry.id} className="flex min-h-row items-center gap-3 border-b border-border">
          <span aria-hidden className="w-5 text-center text-md">
            {entry.emoji || '📄'}
          </span>
          <span className="min-w-0 flex-1">
            <span className="block truncate">{entry.title}</span>
            <span className="block text-xs text-muted-foreground">{format.dateTime(entry.at)}</span>
          </span>
          <Button variant="outlined" compact onClick={() => send('put', `/wiki/pages/${entry.id}/state`, { state: 'current' })}>
            {t('wiki.trash.restore')}
          </Button>
          {purge ? (
            <Button variant="danger" compact onClick={() => send('delete', `/wiki/pages/${entry.id}`)}>
              {t('wiki.trash.purge')}
            </Button>
          ) : null}
        </li>
      ))}
    </ul>
  )
}
