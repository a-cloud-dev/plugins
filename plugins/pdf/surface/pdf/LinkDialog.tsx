import { useRef } from 'react'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useFrame, useHost } from './host.ts'

export function LinkDialog() {
  const { frame, surface } = useHost()
  const say = useWords()
  const field = useRef<HTMLInputElement>(null)
  const url = useFrame((held) => held.link)
  if (!url) return null
  const close = () => frame.set({ link: null })
  const open = () => {
    frame.set({ link: null })
    void surface.open(url).catch(() => frame.set({ told: say(['This address could not be opened.', 'Diese Adresse ließ sich nicht öffnen.']) }))
  }
  const copy = () => {
    field.current?.select()
    document.execCommand('copy')
    frame.set({ link: null, told: say(['The address is copied.', 'Die Adresse ist kopiert.']) })
  }
  return (
    <Dialog words={['This link leads to the web', 'Dieser Verweis führt ins Netz']} submit={['Open address', 'Adresse öffnen']} onClose={close} onSubmit={open} more={<button type="button" onClick={copy}>{say(['Copy address', 'Adresse kopieren'])}</button>}>
      <p className="whole">{say(['Look at the address before you open it. A PDF can show one thing and lead to another.', 'Sieh dir die Adresse an, bevor du sie öffnest. Ein PDF kann das eine zeigen und zum anderen führen.'])}</p>
      <label className="whole">
        <span>{say(['Address', 'Adresse'])}</span>
        <input ref={field} readOnly value={url} />
      </label>
    </Dialog>
  )
}
