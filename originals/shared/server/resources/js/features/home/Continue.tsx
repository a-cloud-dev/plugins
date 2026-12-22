import { entryHref } from '@/features/files/light'
import { Link } from '@inertiajs/react'
import type { FileEntry } from '@/types/api'
import { useFormat, useT } from '@/i18n'
import { Icon } from '@/ui/Icon'
import { fileKind, KIND_ICON } from '@/ui/fileKind'
import { Tile } from '@/ui/Tile'
import { Thumbnail } from '@/ui/Thumbnail'

export function Continue({ entries }: { entries: FileEntry[] }) {
  const t = useT()
  const format = useFormat()
  return (
    <section aria-labelledby="home-continue">
      <h2 id="home-continue" className="mb-2 text-base font-semibold">
        {t('home.continue')}
      </h2>
      <ul className="grid grid-cols-2 gap-3 md:grid-cols-4">
        {entries.slice(0, 4).map((entry) => (
          <li key={entry.id}>
            <Tile href={entryHref(entry)} flush title={entry.name} description={format.modified(entry.modifiedAt)}>
              <span className="relative grid h-20 place-items-center overflow-hidden bg-muted text-muted-foreground">
                {entry.hasThumbnail ? <Thumbnail src={`/files/${entry.id}/thumbnail`} loading="lazy" className="absolute inset-0" /> : <Icon icon={KIND_ICON[fileKind(entry.mime, entry.name, entry.isDir)]} size={24} />}
              </span>
            </Tile>
          </li>
        ))}
      </ul>
      {entries.length > 4 ? (
        <Link href="/files/recent" className="mt-3 inline-block text-sm text-primary hover:underline">
          {t('home.showAll')}
        </Link>
      ) : null}
    </section>
  )
}
