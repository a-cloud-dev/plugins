import { useState } from 'react'
import { Head } from '@inertiajs/react'
import { useLocale, useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { ListSection } from '@/ui/ListSection'
import { Page } from '@/ui/Page'
import type { WikiHome } from '@/types/api'
import { navigate } from '../data/api'
import { NewSpaceDialog } from '../dialogs/NewSpaceDialog'
import { RecentRow, SpaceGrid } from './Cards'
import { FolderIcon, PlusIcon } from 'lucide-react'

export function HomeScreen({ home }: { home: WikiHome }) {
  const t = useT()
  const locale = useLocale()
  const [creating, setCreating] = useState(false)
  const hasPersonal = home.spaces.some((space) => space.personal)
  const personal = () => navigate('post', '/wiki/personal', { locale })
  return (
    <Page title={t('wiki.home.title')}>
      <Head title={t('app.wiki')} />
      {home.spaces.length === 0 ? (
        <Empty
          icon={FolderIcon}
          title={t('wiki.home.empty')}
          body={t('wiki.home.empty.body')}
          action={
            <>
              <Button variant="filled" icon={PlusIcon} onClick={() => setCreating(true)}>
                {t('wiki.space.new')}
              </Button>
              <Button variant="outlined" onClick={personal}>
                {t('wiki.space.personal.create')}
              </Button>
            </>
          }
        />
      ) : (
        <>
          {home.visited.length > 0 ? <ListSection title={t('wiki.home.visited')}>{home.visited.map((item) => <RecentRow key={item.id} item={item} />)}</ListSection> : null}
          {home.starred.length > 0 ? <ListSection title={t('wiki.home.starred')}>{home.starred.map((item) => <RecentRow key={item.id} item={item} />)}</ListSection> : null}
          <ListSection
            title={t('wiki.home.spaces')}
            action={
              <>
                {hasPersonal ? null : (
                  <Button variant="text" compact onClick={personal}>
                    {t('wiki.space.personal.create')}
                  </Button>
                )}
                <Button variant="text" compact icon={PlusIcon} onClick={() => setCreating(true)}>
                  {t('wiki.space.new')}
                </Button>
              </>
            }
          >
            <div className="pt-2">
              <SpaceGrid spaces={home.spaces} />
            </div>
          </ListSection>
          <ListSection title={t('wiki.home.updated')}>
            {home.updated.length === 0 ? <p className="py-2 text-sm text-muted-foreground">{t('wiki.home.updated.empty')}</p> : home.updated.map((item) => <RecentRow key={item.id} item={item} />)}
          </ListSection>
        </>
      )}
      {creating ? <NewSpaceDialog onClose={() => setCreating(false)} /> : null}
    </Page>
  )
}
