import { useLocale, useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { Select } from '@/ui/kit'
import type { WikiStarter } from '@/types/api'
import { navigate } from '../data/api'
import { useDraft } from '../model/draft'
import { EmojiField } from './EmojiField'

const STARTERS: readonly WikiStarter[] = ['blank', 'team', 'knowledge', 'project']

function keyOf(name: string): string {
  return name
    .normalize('NFD')
    .replace(/[^a-zA-Z0-9]/g, '')
    .toUpperCase()
    .slice(0, 6)
}

export function NewSpaceDialog({ onClose }: { onClose: () => void }) {
  const t = useT()
  const locale = useLocale()
  const [form, edit] = useDraft<{ name: string; key: string | null; description: string; emoji: string; starter: WikiStarter; errors: Record<string, string>; busy: boolean }>({ name: '', key: null, description: '', emoji: '📚', starter: 'team', errors: {}, busy: false })
  const { name, key, description, emoji, starter, errors, busy } = form
  const shownKey = key ?? keyOf(name)
  const submit = () => {
    edit({ busy: true })
    navigate('post', '/wiki/spaces', { key: shownKey, name: name.trim(), description, emoji, color: '', defaultRole: null, starter, locale }, { onError: (failed) => edit({ errors: failed }), onSuccess: onClose, onFinish: () => edit({ busy: false }) })
  }
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t('wiki.space.new')}
      width={520}
      closeLabel={t('wiki.close')}
      actions={
        <>
          <Button variant="text" onClick={onClose}>
            {t('wiki.cancel')}
          </Button>
          <Button variant="filled" disabled={busy || name.trim().length === 0 || shownKey.length < 2} onClick={submit}>
            {t('wiki.create')}
          </Button>
        </>
      }
    >
      <div className="grid gap-4 pt-1">
        <div className="flex items-end gap-3">
          <EmojiField value={emoji} onChange={(value) => edit({ emoji: value })} />
          <TextField label={t('wiki.space.name')} value={name} autoFocus error={errors.name} onChange={(event) => edit({ name: event.target.value })} />
        </div>
        <TextField label={t('wiki.space.key')} value={shownKey} helper={t('wiki.space.key.help')} error={errors.key} onChange={(event) => edit({ key: event.target.value.toUpperCase() })} />
        <TextField label={t('wiki.space.description')} value={description} onChange={(event) => edit({ description: event.target.value })} />
        <div className="grid gap-1">
          <span className="text-xs font-medium text-muted-foreground">{t('wiki.space.starter')}</span>
          <Select label={t('wiki.space.starter')} field value={starter} options={STARTERS.map((value) => ({ value, label: t(`wiki.starter.${value}`) }))} onChange={(value) => edit({ starter: value })} />
        </div>
      </div>
    </Dialog>
  )
}
