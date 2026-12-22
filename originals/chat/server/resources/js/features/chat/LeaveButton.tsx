import { useState } from 'react'
import { LogOutIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { chatActions } from './actions'
import type { ChatTranslator } from './messages'

export function LeaveButton({ roomId, t }: { roomId: string; t: ChatTranslator }) {
  const [open, setOpen] = useState(false)
  return (
    <>
      <Button variant="quiet" className="-ml-2 justify-start self-start text-destructive hover:text-destructive" icon={LogOutIcon} onClick={() => setOpen(true)}>
        {t('chat.leave')}
      </Button>
      <Dialog
        open={open}
        onOpenChange={setOpen}
        title={t('chat.leaveConfirm')}
        closeLabel={t('chat.close')}
        actions={
          <DialogActions>
            <Button variant="text" onClick={() => setOpen(false)}>
              {t('chat.cancel')}
            </Button>
            <Button variant="danger" onClick={() => chatActions.leave(roomId)}>
              {t('chat.leave')}
            </Button>
          </DialogActions>
        }
      />
    </>
  )
}
