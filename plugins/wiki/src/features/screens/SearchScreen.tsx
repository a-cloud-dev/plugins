import { Head, Link, router } from '@inertiajs/react'
import { useT } from '@/i18n'
import { Empty } from '@/ui/Empty'
import { Page } from '@/ui/Page'
import { FilterChip } from '@/ui/kit'
import type { WikiPageHit, WikiSpaceView } from '@/types/api'
import { HitText } from './HitText'
import { ClockIcon, FolderIcon, SearchIcon, TagIcon } from 'lucide-react'

type Props = { query: string; hits: WikiPageHit[]; spaces: WikiSpaceView[]; label: string; space: number | null; days: number | null }

const DAYS = [1, 7, 30, 365]

export function SearchScreen({ query, hits, spaces, label, space, days }: Props) {
  const t = useT()
  const go = (change: Record<string, string | number | null>) => {
    const next: Record<string, string | number> = { q: query }
    const merged = { label, space, days, ...change }
    for (const [key, value] of Object.entries(merged)) if (value !== null && value !== '') next[key] = value
    router.get('/wiki/search', next, { preserveState: true })
  }
  const current = spaces.find((entry) => entry.id === space)
  return (
    <Page title={query ? t('wiki.search.results', { query }) : t('wiki.nav.search')}>
      <Head title={t('wiki.nav.search')} />
      <div className="mb-4 flex flex-wrap gap-2">
        <FilterChip label={t('wiki.search.space')} icon={FolderIcon} value={current?.name ?? null} onClear={() => go({ space: null })} entries={spaces.map((entry) => ({ id: String(entry.id), label: `${entry.emoji} ${entry.name}`, onSelect: () => go({ space: entry.id }) }))} />
        <FilterChip label={t('wiki.search.date')} icon={ClockIcon} value={days ? t('wiki.search.lastDays', { n: days }) : null} onClear={() => go({ days: null })} entries={DAYS.map((n) => ({ id: String(n), label: t('wiki.search.lastDays', { n }), onSelect: () => go({ days: n }) }))} />
        {label ? <FilterChip label={t('wiki.labels')} icon={TagIcon} value={label} onClear={() => go({ label: '' })} entries={[]} /> : null}
      </div>
      {hits.length === 0 ? <Empty icon={SearchIcon} title={t('wiki.search.empty')} body={t('wiki.search.empty.body')} /> : null}
      <ol data-keynav className="m-0 list-none p-0 grid gap-4">
        {hits.map((hit) => (
          <li key={hit.id}>
            <Link href={`/wiki/pages/${hit.id}`} className="text-md font-medium text-foreground no-underline hover:underline">
              {hit.emoji} {hit.title}
            </Link>
            <div className="text-xs text-muted-foreground">
              {hit.spaceName}
              {hit.lastEditor ? ` · ${hit.lastEditor}` : ''}
            </div>
            <HitText text={hit.excerpt} />
          </li>
        ))}
      </ol>
    </Page>
  )
}
