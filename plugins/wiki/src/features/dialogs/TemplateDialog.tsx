import { useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { send } from '../data/api'
import { useDraft } from '../model/draft'

type Props = { verb: 'post' | 'put'; url: string; defaultTitle: string; defaultDescription?: string; edit?: boolean; onClose: () => void }

export function TemplateDialog({ verb, url, defaultTitle, defaultDescription = '', edit = false, onClose }: Props) {
  const t = useT()
  const [{ title, description }, change] = useDraft({ title: defaultTitle, description: defaultDescription })
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={edit ? t('wiki.template.edit') : t('wiki.template.save')}
      description={edit ? undefined : t('wiki.template.save.body')}
      width={480}
      closeLabel={t('wiki.close')}
      actions={
        <>
          <Button variant="text" onClick={onClose}>
            {t('wiki.cancel')}
          </Button>
          <Button variant="filled" disabled={!title.trim()} onClick={() => send(verb, url, { title: title.trim(), description }, { onSuccess: onClose })}>
            {t('wiki.save')}
          </Button>
        </>
      }
    >
      <div className="grid gap-4 pt-1">
        <TextField label={t('wiki.page.title')} value={title} autoFocus onChange={(event) => change({ title: event.target.value })} />
        <TextField label={t('wiki.space.description')} value={description} onChange={(event) => change({ description: event.target.value })} />
      </div>
    </Dialog>
  )
}
