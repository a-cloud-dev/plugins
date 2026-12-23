import { useRef } from 'react'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useFrame, useHost } from './host.ts'

export function LinkDialog() {
  const { frame } = useHost()
  const say = useWords()
  const field = useRef<HTMLInputElement>(null)
  const url = useFrame((held) => held.link)
  if (!url) return null
  const close = () => frame.set({ link: null })
  const copy = () => {
    field.current?.select()
    document.execCommand('copy')
    frame.set({ link: null, told: say(['The address is copied.', 'Die Adresse ist kopiert.']) })
  }
  return (
    <Dialog words={['This link leads to the web', 'Dieser Verweis führt ins Netz']} submit={['Copy address', 'Adresse kopieren']} onClose={close} onSubmit={copy}>
      <p className="whole">{say(['Look at the address before you open it. A PDF can show one thing and lead to another.', 'Sieh dir die Adresse an, bevor du sie öffnest. Ein PDF kann das eine zeigen und zum anderen führen.'])}</p>
      <label className="whole">
        <span>{say(['Address', 'Adresse'])}</span>
        <input ref={field} readOnly value={url} />
      </label>
    </Dialog>
  )
}
