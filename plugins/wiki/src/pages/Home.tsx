import { HomeScreen } from '@/features/wiki'
import type { WikiHome } from '@/types/api'
import { wikiLayout } from '@/layouts/WikiLayout'

export default function Home({ home }: { home: WikiHome }) {
  return <HomeScreen home={home} />
}

Home.layout = wikiLayout
