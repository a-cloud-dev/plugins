import { useState, useT, useVisit } from '@a-cloud/ui'
import { Confirm } from './Confirm.tsx'

export function useLeave(unsaved = false) {
  const t = useT()
  const visit = useVisit()
  const [asked, ask] = useState('')
  const leave = (path: string) => (unsaved ? ask(path) : void visit('get', path))
  const question = asked === '' ? null : <Confirm question={t('unsaved')} action={t('unsaved.discard')} onConfirm={() => void visit('get', asked)} onCancel={() => ask('')} />
  return { leave, question }
}
