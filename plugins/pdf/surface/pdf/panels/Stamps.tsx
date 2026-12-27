import { ImagePlus, Stamp, X } from 'lucide-react'
import { useState } from 'react'
import { IconButton } from '../../ui/Button.tsx'
import { useWords } from '../../core/words.ts'
import { takeTool, useFrame, useHost, useMay } from '../host.ts'
import { Colors } from '../LookPicker.tsx'
import { pickedFiles } from '../picked.ts'
import { StampPicture } from '../StampPicture.tsx'
import { drawnStamp, forgetStamp, keepStamp, pictureStamp, STAMPS, type OwnStamp } from '../stamps.ts'

function Own({ off, onUse }: { off: boolean; onUse: (own: OwnStamp, color: string) => void }) {
  const { session } = useHost()
  const say = useWords()
  const [text, setText] = useState('')
  const [color, setColor] = useState('#1855ee')
  const own = useFrame(({ tool, stamp }) => (tool === 'stamp' ? stamp.own : undefined))
  const use = async () => {
    const made = await drawnStamp(text, color)
    if (made) onUse(made, color)
  }
  const picture = async () => {
    const [file] = await pickedFiles('image/png,image/jpeg')
    const made = file && (await pictureStamp(file))
    if (made) onUse(made, color)
    else if (file) session.refuse('picture')
  }
  return (
    <div className="own-stamp">
      <label>
        <span>{say(['Your own words', 'Eigene Wörter'])}</span>
        <input value={text} maxLength={40} disabled={off} onChange={(event) => setText(event.currentTarget.value)} onKeyDown={(event) => event.key === 'Enter' && void use()} />
      </label>
      <Colors value={color} onChange={setColor} />
      <button type="button" disabled={off || !text.trim()} aria-pressed={own !== undefined && own.name === text.trim()} onClick={() => void use()}>
        <Stamp size={18} strokeWidth={1.75} color={color} aria-hidden />
        {say(['Stamp with these words', 'Mit diesen Wörtern stempeln'])}
      </button>
      <button type="button" disabled={off} onClick={() => void picture()}>
        <ImagePlus size={18} strokeWidth={1.75} aria-hidden />
        {say(['Stamp with a picture', 'Mit einem Bild stempeln'])}
      </button>
    </div>
  )
}

export function Stamps() {
  const host = useHost()
  const say = useWords()
  const may = useMay('comment')
  const { stamp, stamps, tool } = useFrame((frame) => frame)
  const use = (name: string, color: string, own?: OwnStamp) => {
    host.frame.set({ stamp: { name, color, own } })
    takeTool(host, 'stamp')
  }
  const known = async (name: string, words: string, color: string) => use(name, color, say(['en', 'de']) === 'en' ? undefined : ((await drawnStamp(words, color)) ?? undefined))
  return (
    <div className="tool-list" role="group" aria-label={say(['Stamps', 'Stempel'])}>
      <h3>{say(['Stamps', 'Stempel'])}</h3>
      {STAMPS.map(({ name, words, color }) => (
        <button key={name} type="button" disabled={!may} aria-pressed={tool === 'stamp' && stamp.name === name} onClick={() => void known(name, say(words), color)}>
          <Stamp size={18} strokeWidth={1.75} color={color} aria-hidden />
          {say(words)}
        </button>
      ))}
      {stamps.map((own) => (
        <div key={own.name} className="kept-stamp">
          <button type="button" disabled={!may} aria-pressed={tool === 'stamp' && stamp.own?.name === own.name} aria-label={say([`Stamp: ${own.name}`, `Stempel: ${own.name}`])} onClick={() => use(own.name, stamp.color, own)}>
            <StampPicture own={own} />
          </button>
          <IconButton words={[`Forget ${own.name}`, `${own.name} vergessen`]} icon={X} onPress={() => forgetStamp(host, own.name)} />
        </div>
      ))}
      <Own off={!may} onUse={(own, color) => (keepStamp(host, own), use(own.name, color, own))} />
    </div>
  )
}
