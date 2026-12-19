import { useLocale, useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { Icon } from '@/ui/Icon'
import { Select } from '@/ui/kit'
import { Tile } from '@/ui/Tile'
import { useAsyncResult } from '@/ui/hooks/useAsyncResult'
import type { WikiSpaceView, WikiTemplate } from '@/types/api'
import { navigate, wikiApi } from '../data/api'
import { useDraft } from '../model/draft'
import { FileTextIcon } from 'lucide-react'

type Props = { space: WikiSpaceView | null; spaces?: readonly WikiSpaceView[]; parent: number | null; initialTitle?: string; onClose: () => void }

const BLANK = ''
const NONE: WikiTemplate[] = []

export function NewPageDialog({ space, spaces = [], parent, initialTitle = '', onClose }: Props) {
  const t = useT()
  const locale = useLocale()
  const [{ title: typedTitle, spaceId, template, busy }, edit] = useDraft<{ title?: string; spaceId?: number; template: string; busy: boolean }>({ template: BLANK, busy: false })
  const title = typedTitle ?? initialTitle
  const target = space ?? spaces.find((entry) => entry.id === spaceId) ?? spaces[0] ?? null
  const targetId = target?.id ?? 0
  const templates = useAsyncResult(targetId ? `${targetId}:${locale}` : null, () => wikiApi.templates(targetId, locale), NONE, 0)
  const submit = () => {
    if (!target) return
    edit({ busy: true })
    navigate('post', `/wiki/spaces/${target.id}/pages`, { parentId: space ? parent : null, title: title.trim(), template: template === BLANK ? null : template, locale }, { onSuccess: onClose, onFinish: () => edit({ busy: false }) })
  }
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t('wiki.page.new')}
      width={560}
      closeLabel={t('wiki.close')}
      actions={
        <>
          <Button variant="text" onClick={onClose}>
            {t('wiki.cancel')}
          </Button>
          <Button variant="filled" disabled={busy || !target} onClick={submit}>
            {t('wiki.create')}
          </Button>
        </>
      }
    >
      <div className="grid gap-4 pt-1">
        {!space && spaces.length > 0 ? (
          <Select
            field
            width={512}
            label={t('wiki.space.name')}
            value={String(targetId)}
            options={spaces.map((entry) => ({ value: String(entry.id), label: `${entry.emoji} ${entry.name}`.trim(), text: entry.name }))}
            onChange={(value) => edit({ spaceId: Number(value), template: BLANK })}
          />
        ) : null}
        <TextField label={t('wiki.page.title')} value={title} autoFocus onChange={(event) => edit({ title: event.target.value })} onKeyDown={(event) => (event.key === 'Enter' ? submit() : undefined)} />
        <div className="grid gap-1">
          <span className="text-xs font-medium text-muted-foreground">{t('wiki.template.choose')}</span>
          <div role="radiogroup" aria-label={t('wiki.template.choose')} className="scroll-thin grid max-h-72 gap-2 overflow-y-auto sm:grid-cols-2">
            <Choice id={BLANK} selected={template === BLANK} emoji="" title={t('wiki.template.blank')} body={t('wiki.template.blank.body')} onPick={(id) => edit({ template: id })} />
            {templates.map((entry) => (
              <Choice key={entry.id} id={entry.id} selected={template === entry.id} emoji={entry.emoji} title={entry.title} body={entry.description} onPick={(id) => edit({ template: id })} />
            ))}
          </div>
        </div>
      </div>
    </Dialog>
  )
}

function Choice({ id, selected, emoji, title, body, onPick }: { id: string; selected: boolean; emoji: string; title: string; body: string; onPick: (id: string) => void }) {
  return (
    <Tile
      selected={selected}
      onClick={() => onPick(id)}
      className="flex items-start gap-3 p-2"
      leading={<span className="flex w-6 shrink-0 justify-center text-md">{emoji || <Icon icon={FileTextIcon} size={18} className="text-muted-foreground" />}</span>}
      title={title}
      description={body}
    />
  )
}
