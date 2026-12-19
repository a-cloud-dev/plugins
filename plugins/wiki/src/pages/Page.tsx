import { PageScreen } from '@/features/wiki'
import type { WikiComment, WikiNode, WikiPageView, WikiSpaceView } from '@/types/api'
import { wikiLayout } from '@/layouts/WikiLayout'

export default function Page(props: { page: WikiPageView; space: WikiSpaceView; tree: WikiNode[]; crumbs: WikiNode[]; comments: WikiComment[] }) {
  return <PageScreen {...props} />
}

Page.layout = wikiLayout
