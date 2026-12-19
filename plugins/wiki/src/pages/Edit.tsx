import { EditScreen } from '@/features/wiki'
import type { WikiDraftView, WikiNode, WikiPageView, WikiSpaceView } from '@/types/api'
import { wikiLayout } from '@/layouts/WikiLayout'

export default function Edit(props: { page: WikiPageView; space: WikiSpaceView; draft: WikiDraftView; tree: WikiNode[]; crumbs: WikiNode[] }) {
  return <EditScreen {...props} />
}

Edit.layout = wikiLayout
