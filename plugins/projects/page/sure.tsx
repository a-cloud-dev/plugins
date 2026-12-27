import { Dialog, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useText } from './model.ts'

type Wanted = { title: string; body?: string; label?: string; run: () => void }

export function useSure() {
  const t = useText()
  const [wanted, setWanted] = useState<Wanted | null>(null)
  const close = () => setWanted(null)
  const agree = () => {
    close()
    wanted?.run()
  }
  const question = wanted === null ? null : (
    <Dialog title={wanted.title} description={wanted.body ?? t('prj.sure.body')} open onClose={close}>
      <Buttons label={wanted.label ?? t('prj.delete')} danger onYes={agree} onClose={close} />
    </Dialog>
  )
  return { ask: setWanted, question }
}
