import { useState } from 'react'
import { useLocale, useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { Checkbox, TextField } from '@/ui/Fields'
import { RowButton } from '@/ui/kit'
import { useAsyncResult } from '@/ui/hooks/useAsyncResult'
import type { WikiPageHit, WikiPageView, WikiSpaceView } from '@/types/api'
import { navigate, send, wikiApi } from '../data/api'

type Props = { mode: 'move' | 'copy'; page: WikiPageView; space: WikiSpaceView; onClose: () => void }

const NONE: WikiPageHit[] = []

export function MoveDialog({ mode, page, space, onClose }: Props) {
  const t = useT()
  const locale = useLocale()
  const [query, setQuery] = useState('')
  const [children, setChildren] = useState(true)
  const hits = useAsyncResult(query.trim() ? query.trim() : null, (text) => wikiApi.find(text), NONE)
  const choices = hits.filter((hit) => hit.id !== page.id)
  const run = (spaceId: number, parentId: number | null) => {
    if (mode === 'move') send('post', `/wiki/pages/${page.id}/move`, { spaceId, parentId, beforeId: null }, { onSuccess: onClose })
    else navigate('post', `/wiki/pages/${page.id}/copy`, { spaceId, parentId, withChildren: children, locale })
  }
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={mode === 'move' ? t('wiki.move.title') : t('wiki.copy.title')}
      description={t('wiki.move.body')}
      width={520}
      closeLabel={t('wiki.close')}
      actions={
        <>
          <Button variant="text" onClick={onClose}>
            {t('wiki.cancel')}
          </Button>
          <Button variant="tonal" onClick={() => run(space.id, null)}>
            {t('wiki.move.top', { space: space.name })}
          </Button>
        </>
      }
    >
      <div className="grid gap-2 pt-1">
        <TextField label={t('wiki.move.search')} value={query} autoFocus onChange={(event) => setQuery(event.target.value)} />
        {mode === 'copy' ? <Checkbox label={t('wiki.copy.children')} checked={children} onChange={(event) => setChildren(event.target.checked)} /> : null}
        <ul aria-label={t('wiki.move.results')} className="m-0 list-none p-0 scroll-thin max-h-60 overflow-y-auto">
          {choices.map((hit) => (
            <li key={hit.id}>
              <RowButton onClick={() => run(hit.spaceId, hit.id)} className="min-h-row gap-3 px-2">
                <span aria-hidden className="w-5 text-center">{hit.emoji || '📄'}</span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate">{hit.title}</span>
                  <span className="block text-xs text-muted-foreground">{hit.spaceName}</span>
                </span>
              </RowButton>
            </li>
          ))}
        </ul>
      </div>
    </Dialog>
  )
}
