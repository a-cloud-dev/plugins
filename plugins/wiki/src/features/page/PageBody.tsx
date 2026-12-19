import { Link } from '@inertiajs/react'
import { PersonMenu } from '@/features/connect/light'
import { RichEditor, type RichEngine } from '@/features/richtext'
import { useFormat, useT } from '@/i18n'
import { PageTitle } from '@/ui/AppHeader'
import { Icon } from '@/ui/Icon'
import { StatusChip } from '@/ui/kit'
import { cn } from '@/ui/cn'
import type { WikiNode, WikiPageView, WikiSpaceView } from '@/types/api'
import { canComment, canEdit } from '../model/context'
import { coverClass, coverImage } from '../model/covers'
import { Attachments } from './Attachments'
import { Labels } from './Labels'
import { Reactions } from './Reactions'
import { LockIcon } from 'lucide-react'

type Props = { page: WikiPageView; space: WikiSpaceView; rich: RichEngine; commenting: boolean; onComment: (quote: string, blockId: string | null) => void }

export function PageBody({ page, space, rich, commenting, onComment }: Props) {
  const t = useT()
  const format = useFormat()
  const image = coverImage(page.cover)
  const cover = image ? 'bg-muted' : coverClass(page.cover)
  return (
    <article className={cn('mx-auto max-w-180 px-4 pb-16 md:px-6', cover ? 'pt-0' : 'pt-6')}>
      {cover ? <div aria-hidden className={cn('mt-4 mb-4 h-32 rounded-lg bg-cover bg-center', cover)} style={image ? { backgroundImage: `url(${image})` } : undefined} /> : null}
      {page.emoji ? (
        <div aria-hidden className="mb-1 text-4xl leading-tight">
          {page.emoji}
        </div>
      ) : null}
      <PageTitle className="mb-2 [overflow-wrap:anywhere]">{page.title || t('wiki.untitled')}</PageTitle>
      <div className="mb-3 flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted-foreground">
        <PersonMenu person={{ name: page.owner.name }}>
          <span>{t('wiki.page.owner', { name: page.owner.name })}</span>
        </PersonMenu>
        {page.lastEditor && page.lastEditedAt ? <span>{t('wiki.page.edited', { name: page.lastEditor.name, when: format.modified(page.lastEditedAt) })}</span> : null}
        <span>{t.plural('wiki.page.views', page.viewers)}</span>
        {page.restricted ? <StatusChip label={t('wiki.page.restricted')} icon={<Icon icon={LockIcon} size={14} />} /> : null}
        {space.archived ? <StatusChip label={t('wiki.space.archived')} /> : null}
        {page.hasDraft ? <StatusChip tone="warning" label={t('wiki.page.hasDraft')} /> : null}
      </div>
      <Labels pageId={page.id} labels={page.labels} editable={canEdit(page.role)} />
      <div className="mt-4">
        <RichEditor rich={rich} editable={false} onComment={canComment(page.role) && commenting ? onComment : undefined} />
      </div>
      <div className="mt-8 grid gap-4 print:hidden">
        <Attachments pageId={page.id} editable={canEdit(page.role) && !space.archived} />
        <Reactions pageId={page.id} reactions={page.reactions} />
        <Backlinks nodes={page.backlinks} />
      </div>
    </article>
  )
}

function Backlinks({ nodes }: { nodes: readonly WikiNode[] }) {
  const t = useT()
  if (nodes.length === 0) return null
  return (
    <section aria-label={t('wiki.backlinks')}>
      <h2 className="mb-1 text-sm font-medium text-muted-foreground">{t('wiki.backlinks')}</h2>
      <ul className="m-0 list-none p-0">
        {nodes.map((node) => (
          <li key={node.id}>
            <Link href={`/wiki/pages/${node.id}`} className="text-sm text-foreground hover:underline">
              {node.emoji} {node.title}
            </Link>
          </li>
        ))}
      </ul>
    </section>
  )
}
