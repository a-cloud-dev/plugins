import { useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useHost } from './host.ts'

export function SignedDialog() {
  const { session, saving } = useHost()
  const say = useWords()
  const [asking, setAsking] = useState(false)
  const waiting = useRef<((may: boolean) => void)[]>([])
  useEffect(() => {
    session.mayBreak = () =>
      new Promise((resolve) => {
        waiting.current.push(resolve)
        setAsking(true)
      })
  }, [session])
  if (!asking) return null
  const answer = (may: boolean) => {
    setAsking(false)
    waiting.current.splice(0).forEach((resolve) => resolve(may))
  }
  return (
    <Dialog
      words={['This file is signed', 'Diese Datei ist signiert']}
      submit={['Change it anyway', 'Trotzdem ändern']}
      onClose={() => answer(false)}
      onSubmit={() => answer(true)}
      more={
        <button type="button" className="ac-button" onClick={() => (answer(false), void saving.copy(session.refuse))}>
          {say(['Work on a copy', 'An einer Kopie arbeiten'])}
        </button>
      }
    >
      <p className="whole">{say(['Your change is saved in this file. Other programs may then say that the signature is no longer valid.', 'Deine Änderung wird in dieser Datei gespeichert. Andere Programme melden dann womöglich, dass die Signatur nicht mehr gilt.'])}</p>
    </Dialog>
  )
}
