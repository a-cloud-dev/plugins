import { useFormat, useT } from '@/i18n'
import { RowLink } from '@/ui/RowLink'
import type { WikiRecent } from '@/types/api'

export function WikiToday({ pages }: { pages: WikiRecent[] }) {
  const t = useT()
  const format = useFormat()
  return (
    <section aria-labelledby="home-wiki">
      <h2 id="home-wiki" className="mb-1 text-md font-semibold">
        {t('wiki.today')}
      </h2>
      <ul className="m-0 list-none p-0">
        {pages.map((page) => (
          <li key={page.id}>
            <RowLink href={`/wiki/pages/${page.id}`}>
              <span aria-hidden className="w-5 text-center text-md">
                {page.emoji || '📄'}
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate">{page.title}</span>
                <span className="block truncate text-xs text-muted-foreground">
                  {page.spaceName}
                  {page.editor ? ` · ${page.editor}` : ''}
                </span>
              </span>
              <span className="shrink-0 text-xs text-muted-foreground">{format.modified(page.at)}</span>
            </RowLink>
          </li>
        ))}
      </ul>
    </section>
  )
}
