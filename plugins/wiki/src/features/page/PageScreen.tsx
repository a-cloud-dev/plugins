import { Suspense, lazy } from 'react'
import { Head } from '@inertiajs/react'
import { useT } from '@/i18n'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import type { WikiComment, WikiNode, WikiPageView, WikiSpaceView } from '@/types/api'
import { anchorsOf, type Anchor } from '../model/anchors'
import { useDraft } from '../model/draft'
import { canComment } from '../model/context'
import { PageBody } from './PageBody'
import { PageHeader } from './PageHeader'
import { useRichPage } from './useRichPage'

const CommentsPanel = lazy(() => import('./CommentsPanel').then((m) => ({ default: m.CommentsPanel })))

type Props = { page: WikiPageView; space: WikiSpaceView; tree: WikiNode[]; crumbs: WikiNode[]; comments: WikiComment[] }

export function PageScreen(props: Props) {
  return <Loaded key={`${props.page.id}:${props.page.version}`} {...props} />
}

function Loaded({ page, space, tree, crumbs, comments }: Props) {
  const t = useT()
  const [{ panel, draft, active }, edit] = useDraft<{ panel: boolean; draft: Anchor | null; active: number | null }>({ panel: false, draft: null, active: null })
  const children = tree.filter((node) => node.parentId === page.id).map((node) => ({ id: node.id, title: node.title, emoji: node.emoji }))
  const rich = useRichPage({
    model: page.model,
    editable: false,
    label: page.title,
    children,
    onAnchor: (id) => edit({ active: id, panel: true }),
  })
  const anchors = anchorsOf(comments, active)
  useLoadOnChange(JSON.stringify(anchors), () => rich?.setAnchors(anchors))
  const open = comments.filter((comment) => comment.parentId === null && comment.resolvedAt === null).length
  return (
    <div className="flex h-full">
      <Head title={page.title || t('wiki.untitled')} />
      <div className="scroll-thin min-w-0 flex-1 overflow-y-auto print:overflow-visible">
        <PageHeader page={page} space={space} crumbs={crumbs} commentCount={open} panel={panel} onPanel={() => edit({ panel: !panel })} />
        {rich ? <PageBody page={page} space={space} rich={rich} commenting onComment={(quote, blockId) => edit({ draft: { quote, blockId }, panel: true })} /> : <p className="p-12 text-muted-foreground">{t('wiki.page.cannotOpen')}</p>}
      </div>
      {panel ? (
        <Suspense fallback={null}>
          <CommentsPanel pageId={page.id} comments={comments} canComment={canComment(page.role)} admin={page.role === 'admin'} draft={draft} active={active} onActive={(id) => edit({ active: id })} onDraftDone={() => edit({ draft: null })} onClose={() => edit({ panel: false })} />
        </Suspense>
      ) : null}
    </div>
  )
}
