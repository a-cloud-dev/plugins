import { useState } from 'react'
import { Head } from '@inertiajs/react'
import { useFormat, useT } from '@/i18n'
import { PageTitle } from '@/ui/AppHeader'
import { Avatar } from '@/ui/Avatar'
import { Button } from '@/ui/Button'
import { Skeleton } from '@/ui/Skeleton'
import { RowButton, Select } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { useAsyncResult } from '@/ui/hooks/useAsyncResult'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { ResizablePane } from '@/ui/ResizablePane'
import type { WikiNode, WikiPageView, WikiSpaceView, WikiVersionView } from '@/types/api'
import { navigate, wikiApi } from '../data/api'
import { canEdit } from '../model/context'
import { diffLines, linesOf, type Line } from '../model/diff'
import { ArrowLeftIcon } from 'lucide-react'

type Props = { page: WikiPageView; space: WikiSpaceView; versions: WikiVersionView[]; tree: WikiNode[]; crumbs: WikiNode[] }

async function compare(pageId: number, key: string): Promise<Line[] | 'failed'> {
  return compareLines(pageId, key).catch(() => 'failed' as const)
}

async function compareLines(pageId: number, key: string): Promise<Line[]> {
  const [current, previous] = key.split(':').map(Number)
  const after = await wikiApi.version(pageId, current ?? 0)
  const before = previous ? await wikiApi.version(pageId, previous) : null
  return diffLines(before ? linesOf(before.model) : [], linesOf(after.model))
}

export function HistoryScreen({ page, versions }: Props) {
  const t = useT()
  const narrow = useIsPhone()
  const format = useFormat()
  const [pair, setPair] = useState<{ to: number | null; from: number | null }>({ to: null, from: null })
  const selected = pair.to ?? versions[0]?.number ?? 0
  const index = versions.findIndex((entry) => entry.number === selected)
  const previous = pair.from ?? versions[index + 1]?.number ?? 0
  const current = versions[index]
  const older = versions.filter((entry) => entry.number < selected)
  const lines = useAsyncResult<Line[] | 'failed' | null>(selected ? `${selected}:${previous}` : null, (key) => compare(page.id, key), null, 0)
  return (
    <div className="flex h-full flex-col md:flex-row">
      <Head title={`${page.title} – ${t('wiki.page.history')}`} />
      <div className="scroll-thin min-h-0 min-w-0 flex-1 overflow-y-auto px-4 py-4 md:px-6">
        <div className="max-w-240">
          <header className="mb-2 flex min-h-toolbar flex-wrap items-center gap-2">
            <PageTitle className="min-w-60 flex-1">{t('wiki.history.title', { title: page.title })}</PageTitle>
            <Button variant="text" icon={ArrowLeftIcon} href={`/wiki/pages/${page.id}`}>
              {t('wiki.history.back')}
            </Button>
          </header>
          {current ? (
            <div className="mb-4 flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
              <Select label={t('wiki.history.to')} field width={140} value={String(selected)} options={versions.map((entry) => ({ value: String(entry.number), label: t('wiki.history.version', { number: entry.number }) }))} onChange={(value) => setPair({ to: Number(value), from: null })} />
              <span>{t('wiki.history.against')}</span>
              <Select label={t('wiki.history.from')} field width={140} value={String(previous)} options={[{ value: '0', label: t('wiki.history.none') }, ...older.map((entry) => ({ value: String(entry.number), label: t('wiki.history.version', { number: entry.number }) }))]} onChange={(value) => setPair({ to: selected, from: Number(value) })} />
            </div>
          ) : null}
          {lines === 'failed' ? (
            <p role="alert" className="text-sm text-destructive">
              {t('wiki.load.failed')}
            </p>
          ) : lines === null ? (
            <Skeleton rows={6} />
          ) : (
            <div role="region" aria-label={t('wiki.history.changes')} className="grid gap-0.5">
              {lines.map((line, position) => (
                <DiffLine key={position} line={line} />
              ))}
            </div>
          )}
        </div>
      </div>
      <ResizablePane storageKey="wiki-history" side="right" defaultWidth={320} minWidth={240} maxWidth={520} disabled={narrow} aria-label={t('wiki.page.history')} className="max-h-60 border-t border-border md:max-h-none md:border-t-0 md:border-l">
        <div className="scroll-thin min-h-0 flex-1 overflow-y-auto p-2">
        <ul className="m-0 list-none p-0 grid gap-px">
          {versions.map((entry) => (
            <li key={entry.number}>
              <RowButton aria-current={entry.number === selected ? 'true' : undefined} onClick={() => setPair({ to: entry.number, from: null })} className={cn('items-start gap-3 p-2', entry.number === selected && 'bg-accent')}>
                <Avatar name={entry.author?.name ?? '?'} id={entry.author?.id ?? 0} size={24} />
                <span className="min-w-0 flex-1">
                  <span className="block text-sm font-medium">{t('wiki.history.version', { number: entry.number })}</span>
                  <span className="block text-xs text-muted-foreground">
                    {entry.author?.name ?? t('wiki.person.removed')} · {format.dateTime(entry.createdAt)}
                  </span>
                  {entry.summary ? <span className="block text-xs">{entry.summary}</span> : null}
                </span>
              </RowButton>
              {canEdit(page.role) && entry.number !== page.version ? (
                <div className="pl-11">
                  <Button variant="text" compact onClick={() => navigate('post', `/wiki/pages/${page.id}/versions/${entry.number}/restore`, {})}>
                    {t('wiki.history.restore')}
                  </Button>
                </div>
              ) : null}
            </li>
          ))}
        </ul>
        </div>
      </ResizablePane>
    </div>
  )
}

const KINDS = { added: 'bg-signal-green/15', removed: 'bg-signal-red/15 line-through', same: 'text-muted-foreground' }

function DiffLine({ line }: { line: Line }) {
  const mark = line.kind === 'added' ? '+' : line.kind === 'removed' ? '−' : ' '
  return (
    <div className={cn('flex gap-3 rounded-sm px-3 py-1 text-sm', KINDS[line.kind])}>
      <span aria-hidden className="w-3 shrink-0 text-center text-muted-foreground">
        {mark}
      </span>
      <span className="[overflow-wrap:anywhere]">{line.text}</span>
    </div>
  )
}
