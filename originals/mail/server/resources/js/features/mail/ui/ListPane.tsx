import { appSearchHref, wantsEverywhere } from '@/features/search/light'
import { useReducer, type RefObject } from 'react'
import type { MailListView, MailRowView, MailboxView } from '@/types/api'
import { PageTitle } from '@/ui/AppHeader'
import { IconButton } from '@/ui/Button'
import { SearchField } from '@/ui/kit'
import { ResizablePane } from '@/ui/ResizablePane'
import { useIsTablet } from '@/ui/hooks/useMediaQuery'
import { cn } from '@/ui/cn'
import { PAGE_SIZE, go, mailUrl, mailboxLabel, placeOf } from '../model/nav'
import { useMailT, type MailTranslator } from '../messages'
import { rowTarget, type MailActions } from '../state/actions'
import { ThreadRow } from './ThreadRow'
import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react'

type Props = {
  mailboxes: MailboxView[]
  list: MailListView
  openThread: number | null
  actions: MailActions
  searchRef: RefObject<HTMLInputElement | null>
  hideOnPhone: boolean
}

function title(mailboxes: MailboxView[], list: MailListView, t: MailTranslator): string {
  const found = mailboxes.find((mailbox) => mailbox.id === list.folder)
  return found ? mailboxLabel(found, t) : t('mail.searchResults')
}

type SearchProps = { query: string; home: number | null; inputRef: RefObject<HTMLInputElement | null> }

function SearchBox({ query, home, inputRef }: SearchProps) {
  const t = useMailT()
  const [text, setText] = useReducer((_: string, next: string) => next, query)
  const submit = () => {
    const wanted = text.trim()
    go(mailUrl({ folder: wanted ? null : home, query: wanted, offset: 0 }))
  }
  return (
    <SearchField
      label={t('mail.search')}
      placeholder={t('mail.search.placeholder')}
      clearLabel={t('mail.search.clear')}
      value={text}
      inputRef={inputRef}
      onChange={setText}
      onKeyDown={(event) => {
        if (!wantsEverywhere(event) || text.trim() === '') return
        event.preventDefault()
        go(appSearchHref(text, 'mail'))
      }}
      onClear={() => {
        setText('')
        if (query) go(mailUrl({ folder: home, query: '', offset: 0 }))
      }}
      onSubmit={submit}
    />
  )
}

export function ListPane({ mailboxes, list, openThread, actions, searchRef, hideOnPhone }: Props) {
  const t = useMailT()
  const narrow = useIsTablet()
  const place = placeOf(list)
  const page = (offset: number) => go(mailUrl({ ...place, offset }))
  const archive = (row: MailRowView) => actions.move([rowTarget(row, list.folder)], actions.archiveTo, row)
  const remove = (row: MailRowView) => actions.move([rowTarget(row, list.folder)], actions.removal, row)
  const star = (row: MailRowView) => actions.flag([rowTarget(row, list.folder)], 'flagged', !row.flagged)
  return (
    <ResizablePane
      as="section"
      storageKey="mail-list"
      side="left"
      defaultWidth={480}
      minWidth={280}
      maxWidth={680}
      disabled={narrow}
      aria-label={t('mail.list')}
      className={cn('h-full w-full border-r border-border lg:w-panel', hideOnPhone && 'hidden lg:flex')}
    >
      <div className="flex h-toolbar shrink-0 items-center gap-2 border-b border-border px-4">
        <PageTitle size="md" className="shrink-0">{title(mailboxes, list, t)}</PageTitle>
        <div className="min-w-0 flex-1">
          <SearchBox key={`${list.folder}:${list.query}`} query={list.query} home={mailboxes[0]?.id ?? null} inputRef={searchRef} />
        </div>
      </div>
      {list.rows.length === 0 ? (
        <p className="px-4 py-8 text-center text-base text-muted-foreground">{list.query ? t('mail.empty.search') : t('mail.empty.folder')}</p>
      ) : (
        <ul role="list" className="scroll-thin m-0 min-h-0 flex-1 list-none overflow-y-auto p-0">
          {list.rows.map((row) => (
            <ThreadRow
              key={`${row.message.mailboxId}:${row.message.uid}`}
              row={row}
              selected={row.threadId === openThread}
              archiveLabel={actions.archiveTo === 'inbox' ? t('mail.moveToInbox') : t('mail.archive')}
              removeLabel={actions.removal === 'delete' ? t('mail.deleteForever') : t('mail.delete')}
              onOpen={() => void actions.open(row)}
              onArchive={() => void archive(row)}
              onRemove={() => void remove(row)}
              onStar={() => void star(row)}
              payload={rowTarget(row, list.folder)}
            />
          ))}
        </ul>
      )}
      {list.offset > 0 || list.hasMore ? (
        <div className="flex h-toolbar shrink-0 items-center justify-end gap-1 border-t border-border px-3 text-sm text-muted-foreground">
          <span className="mr-2 tabular-nums">{list.offset + 1}–{list.offset + list.rows.length}</span>
          <IconButton small icon={ChevronLeftIcon} label={t('mail.newer')} disabled={list.offset === 0} onClick={() => page(Math.max(list.offset - PAGE_SIZE, 0))} />
          <IconButton small icon={ChevronRightIcon} label={t('mail.older')} disabled={!list.hasMore} onClick={() => page(list.offset + PAGE_SIZE)} />
        </div>
      ) : null}
    </ResizablePane>
  )
}
