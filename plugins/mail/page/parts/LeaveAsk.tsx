import { useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, leaveWhy } from '../shared/format.ts'

export function LeaveAsk({ name, message, link, teller, onClose, onLeft }: { name: string; message: string; link: string; teller: Teller; onClose: () => void; onLeft: () => void }) {
  const t = useT()
  const leave = async () => {
    if ((await teller.ask('post', post('/leave'), { message })) === null) return
    teller.say(t('leave.waiting'))
    onLeft()
  }
  return <Confirm title={fill(t('leave.ask'), { name })} why={leaveWhy(t, link)} yes={t('unsubscribe')} onClose={onClose} onYes={() => void leave()} />
}
