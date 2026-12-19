import { SearchScreen } from '@/features/wiki'
import type { WikiPageHit, WikiSpaceView } from '@/types/api'
import { wikiLayout } from '@/layouts/WikiLayout'

export default function Search(props: { query: string; hits: WikiPageHit[]; spaces: WikiSpaceView[]; label: string; space: number | null; days: number | null }) {
  return <SearchScreen {...props} />
}

Search.layout = wikiLayout
