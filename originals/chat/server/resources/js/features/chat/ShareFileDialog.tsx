import { useState } from 'react'
import type { PickableFile } from '@/ui/FileNodePicker'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { ToggleChip } from '@/ui/kit'
import { chatActions } from './actions'
import type { ChatTranslator } from './messages'
import { FILE_ROLES, type FileRole } from './model/files'

type Props = { roomId: string; file: PickableFile; t: ChatTranslator; onClose: () => void }

export function ShareFileDialog({ roomId, file, t, onClose }: Props) {
  const [role, setRole] = useState<FileRole>('viewer')
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t('chat.files.share')}
      description={file.name}
      closeLabel={t('chat.close')}
      width={420}
      actions={
        <DialogActions>
          <Button variant="text" onClick={onClose}>
            {t('chat.cancel')}
          </Button>
          <Button variant="filled" onClick={() => chatActions.shareFile(roomId, { fileId: file.id, role }, { onFinish: onClose })}>
            {t('chat.files.shareGo')}
          </Button>
        </DialogActions>
      }
    >
      <div className="flex flex-col gap-2">
        <span className="text-xs font-medium text-muted-foreground">{t('chat.files.role')}</span>
        <div className="flex gap-2">
          {FILE_ROLES.map((value) => (
            <ToggleChip key={value} label={t(`chat.files.role.${value}`)} pressed={role === value} onChange={() => setRole(value)} />
          ))}
        </div>
        <p className="text-sm text-muted-foreground">{t(`chat.files.help.${role}`)}</p>
      </div>
    </Dialog>
  )
}
