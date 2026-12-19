import { useReducer } from 'react'
import { Head, router } from '@inertiajs/react'
import { RichEditor } from '@/features/richtext'
import { sendAttachment } from '@/http/attach'
import { useFormat, useT } from '@/i18n'
import { Button, IconButton } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { cn } from '@/ui/cn'
import { InlineInput } from '@/ui/kit'
import { useDebouncedCallback } from '@/ui/hooks/useDebouncedCallback'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import type { WikiDraftView, WikiNode, WikiPageView, WikiSpaceView } from '@/types/api'
import { navigate, wikiApi } from '../data/api'
import { useRichPage } from '../page/useRichPage'
import { PublishDialog } from './PublishDialog'
import { CloudCheckIcon, EllipsisIcon, Trash2Icon } from 'lucide-react'

type Props = { page: WikiPageView; space: WikiSpaceView; draft: WikiDraftView; tree: WikiNode[]; crumbs: WikiNode[] }

type Saving = 'idle' | 'dirty' | 'saving' | 'saved' | 'failed'
type State = { title: string; status: Saving; savedAt: number; publishing: boolean; edits: number }
type Action = Partial<State> | { edited: true }

function reduce(state: State, action: Action): State {
  return 'edited' in action ? { ...state, status: 'dirty', edits: state.edits + 1 } : { ...state, ...action }
}

export function EditScreen(props: Props) {
  return <Editing key={`${props.page.id}:${props.draft.updatedAt}`} {...props} />
}

function Editing({ page, space, draft, tree }: Props) {
  const t = useT()
  const format = useFormat()
  const [state, dispatch] = useReducer(reduce, { title: draft.title, status: 'idle', savedAt: draft.fromDraft ? draft.updatedAt : 0, publishing: false, edits: 0 })
  const children = tree.filter((node) => node.parentId === page.id).map((node) => ({ id: node.id, title: node.title, emoji: node.emoji }))
  const rich = useRichPage({ model: draft.model, editable: true, label: t('wiki.edit.canvas'), children, onChange: () => dispatch({ edited: true }) })
  const flush = async () => {
    if (!rich) return
    dispatch({ status: 'saving' })
    try {
      const saved = await wikiApi.saveDraft(page.id, { title: state.title, model: rich.snapshot() })
      dispatch({ savedAt: saved.savedAt, status: 'saved' })
    } catch {
      dispatch({ status: 'failed' })
    }
  }
  const later = useDebouncedCallback(() => void flush(), 1200)
  useLoadOnChange(String(state.edits), () => (state.edits > 0 ? later() : undefined))
  const publish = async (summary: string, overwrite: boolean) => {
    if (!rich) return
    await wikiApi.publish(page.id, { title: state.title, model: rich.snapshot(), expectedVersion: overwrite ? null : draft.baseVersion, summary })
    notify(t('wiki.publish.done'))
    router.visit(`/wiki/pages/${page.id}`)
  }
  const { title, status, savedAt } = state
  const label = status === 'saving' ? t('wiki.edit.saving') : status === 'failed' ? t('wiki.edit.failed') : status === 'dirty' ? t('wiki.edit.unsaved') : savedAt ? t('wiki.edit.saved', { when: format.modified(savedAt) }) : ''
  return (
    <div className="scroll-thin h-full overflow-y-auto">
      <Head title={`${title || t('wiki.untitled')} – ${t('wiki.edit.title')}`} />
      <header className="sticky top-0 z-20 flex min-h-toolbar items-center gap-2 border-b border-border bg-background px-4 py-1 md:px-6">
        <p role="status" className={cn('flex-1 truncate text-sm', status === 'failed' ? 'text-destructive' : 'text-muted-foreground')}>
          {space.emoji} {space.name} · {label}
        </p>
        <Menu
          align="end"
          trigger={<IconButton icon={EllipsisIcon} label={t('wiki.page.more')} />}
          entries={[
            { id: 'save', label: t('wiki.edit.saveDraft'), icon: CloudCheckIcon, onSelect: () => void flush().then(() => notify(t('wiki.edit.draftSaved'))) },
            { id: 'discard', label: page.published ? t('wiki.edit.discard') : t('wiki.edit.cancelNew'), icon: Trash2Icon, danger: true, onSelect: () => navigate('delete', `/wiki/pages/${page.id}/draft`, {}, { onError: () => notifyError(t('wiki.edit.failed')) }) },
          ]}
        />
        <Button variant="text" href={page.published ? `/wiki/pages/${page.id}` : '/wiki'}>
          {t('wiki.edit.close')}
        </Button>
        <Button variant="filled" disabled={title.trim().length === 0} onClick={() => dispatch({ publishing: true })}>
          {t('wiki.publish')}
        </Button>
      </header>
      <div className="mx-auto max-w-180 px-4 pt-6 pb-16 md:px-6">
        <InlineInput label={t('wiki.page.title')} placeholder={t('wiki.page.title.placeholder')} value={title} variant="title" width="100%" autoFocus={!page.published} onChange={(event) => dispatch({ title: event.target.value, status: 'dirty', edits: state.edits + 1 })} />
        <div className="mt-3">{rich ? <RichEditor rich={rich} editable attach={async (file) => ({ ...(await sendAttachment(file, page.id)) })} /> : <p>{t('wiki.page.cannotOpen')}</p>}</div>
      </div>
      {state.publishing ? <PublishDialog first={!page.published} onPublish={publish} onClose={() => dispatch({ publishing: false })} /> : null}
    </div>
  )
}
