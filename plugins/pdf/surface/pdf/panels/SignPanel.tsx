import { Check, Dot, Signature, Trash2, Type, X } from 'lucide-react'
import { useWords } from '../../core/words.ts'
import { takeTool, useFrame, useHost, useMay, useSession } from '../host.ts'
import { SignaturePicture } from '../SignatureDialog.tsx'
import { PanelFrame } from './Panel.tsx'
import { ToolList, type Choice } from './ToolList.tsx'

const FILL: readonly Choice[] = [
  { tool: 'type', words: ['Write text', 'Text schreiben'], icon: Type },
  { tool: 'check', words: ['Tick', 'Häkchen'], icon: Check },
  { tool: 'cross', words: ['Cross', 'Kreuz'], icon: X },
  { tool: 'dot', words: ['Dot', 'Punkt'], icon: Dot },
]

export function SignPanel() {
  const host = useHost()
  const say = useWords()
  const may = useMay('comment')
  const { signature, tool } = useFrame((frame) => frame)
  const fields = useSession((state) => state.view.fields.length)
  const forget = () => {
    host.surface.send('signature', null)
    host.frame.set({ signature: null, tool: 'select' })
  }
  return (
    <PanelFrame words={['Fill and sign', 'Ausfüllen und unterschreiben']}>
      {fields > 0 ? <p className="soft">{say([`This file has ${fields} fields. Write straight into them.`, `Diese Datei hat ${fields} Felder. Schreib direkt hinein.`])}</p> : null}
      <ToolList label={['Fill in', 'Ausfüllen']} choices={FILL} off={!may} />
      <div className="tool-list" role="group" aria-label={say(['Signature', 'Unterschrift'])}>
        <h3>{say(['Signature', 'Unterschrift'])}</h3>
        {signature ? (
          <button type="button" className="own-signature" aria-pressed={tool === 'sign'} disabled={!may} aria-label={`${say(['Place my signature', 'Meine Unterschrift setzen'])}${'text' in signature ? `: ${signature.text}` : ''}`} onClick={() => takeTool(host, 'sign')}>
            <SignaturePicture signature={signature} />
          </button>
        ) : null}
        <button type="button" disabled={!may} onClick={() => host.frame.set({ dialog: 'signature' })}>
          <Signature size={18} strokeWidth={1.75} aria-hidden />
          {signature ? say(['New signature', 'Neue Unterschrift']) : say(['Draw a signature', 'Unterschrift zeichnen'])}
        </button>
        {signature ? (
          <button type="button" onClick={forget}>
            <Trash2 size={18} strokeWidth={1.75} aria-hidden />
            {say(['Forget my signature', 'Meine Unterschrift vergessen'])}
          </button>
        ) : null}
        {tool === 'sign' ? <p className="soft">{say(['Click where the signature belongs.', 'Klicke dorthin, wo die Unterschrift stehen soll.'])}</p> : null}
      </div>
      <p className="soft">{say(['This is a drawn signature. It is not a certificate.', 'Das ist eine gezeichnete Unterschrift, kein Zertifikat.'])}</p>
    </PanelFrame>
  )
}
