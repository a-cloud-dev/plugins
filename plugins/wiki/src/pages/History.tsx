import { HistoryScreen } from '@/features/wiki'
import type { WikiNode, WikiPageView, WikiSpaceView, WikiVersionView } from '@/types/api'
import { wikiLayout } from '@/layouts/WikiLayout'

export default function History(props: { page: WikiPageView; space: WikiSpaceView; versions: WikiVersionView[]; tree: WikiNode[]; crumbs: WikiNode[] }) {
  return <HistoryScreen {...props} />
}

History.layout = wikiLayout
