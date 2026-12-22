import type { MailRuleView, MailVacationView, MailboxView } from '@/types/api'
import { Dialog } from '@/ui/Dialog'
import { useMailT } from '../messages'
import { RulesList } from './RulesList'
import { VacationForm } from './VacationForm'

type Props = { rules: MailRuleView[]; vacation: MailVacationView; mailboxes: MailboxView[]; onClose: () => void }

export function RulesDialog({ rules, vacation, mailboxes, onClose }: Props) {
  const t = useMailT()
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())} title={t('mail.rules.dialog')} width={640}>
      <div className="grid max-h-140 gap-6 overflow-y-auto pr-1">
        <VacationForm vacation={vacation} />
        <RulesList rules={rules} mailboxes={mailboxes} />
      </div>
    </Dialog>
  )
}
