import { useState } from 'react'
import { Head, router } from '@inertiajs/react'
import { useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { ListSection } from '@/ui/ListSection'
import { Page } from '@/ui/Page'
import { SearchField } from '@/ui/kit'
import type { WikiSpaceView } from '@/types/api'
import { NewSpaceDialog } from '../dialogs/NewSpaceDialog'
import { SpaceGrid } from './Cards'
import { PlusIcon, SearchIcon } from 'lucide-react'

type Props = { spaces: WikiSpaceView[]; archived: WikiSpaceView[]; query: string }

export function SpacesScreen({ spaces, archived, query }: Props) {
  const t = useT()
  const [typed, setText] = useState<string | null>(null)
  const text = typed ?? query
  const [creating, setCreating] = useState(false)
  const starred = spaces.filter((space) => space.starred)
  const rest = spaces.filter((space) => !space.starred)
  return (
    <Page
      title={t('wiki.nav.spaces')}
      actions={
        <Button variant="filled" icon={PlusIcon} onClick={() => setCreating(true)}>
          {t('wiki.space.new')}
        </Button>
      }
    >
      <Head title={t('wiki.nav.spaces')} />
      <div className="mb-4">
        <SearchField label={t('wiki.spaces.filter')} placeholder={t('wiki.spaces.filter')} clearLabel={t('wiki.search.clear')} value={text} maxWidth={480} onChange={setText} onClear={() => router.get('/wiki/spaces', {}, { preserveState: true, onSuccess: () => setText(null) })} onSubmit={() => router.get('/wiki/spaces', { q: text }, { preserveState: true })} />
      </div>
      {spaces.length === 0 ? <Empty icon={SearchIcon} title={t('wiki.spaces.empty')} body={t('wiki.spaces.empty.body')} /> : null}
      {starred.length > 0 ? (
        <ListSection title={t('wiki.home.starred')}>
          <div className="pt-2"><SpaceGrid spaces={starred} /></div>
        </ListSection>
      ) : null}
      {rest.length > 0 ? (
        <ListSection title={t('wiki.spaces.all')}>
          <div className="pt-2"><SpaceGrid spaces={rest} /></div>
        </ListSection>
      ) : null}
      {archived.length > 0 ? (
        <ListSection title={t('wiki.spaces.archived')}>
          <div className="pt-2"><SpaceGrid spaces={archived} /></div>
        </ListSection>
      ) : null}
      {creating ? <NewSpaceDialog onClose={() => setCreating(false)} /> : null}
    </Page>
  )
}
