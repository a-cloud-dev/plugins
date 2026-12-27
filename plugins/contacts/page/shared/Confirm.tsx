import { Dialog } from '@a-cloud/ui'

type Props = { question: string; action: string; busy?: boolean; onConfirm: () => void; onCancel: () => void }

export function Confirm({ question, action, busy, onConfirm, onCancel }: Props) {
  const end = question.lastIndexOf('? ') + 1
  const [title, description] = end === 0 ? [question, undefined] : [question.slice(0, end), question.slice(end + 1)]
  return <Dialog title={title} description={description} open confirm={{ label: action, danger: true, disabled: busy }} onConfirm={onConfirm} onClose={onCancel} />
}
