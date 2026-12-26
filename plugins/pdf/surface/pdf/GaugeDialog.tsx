import { useState } from 'react'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { takeTool, useHost } from './host.ts'
import { keepPlan, lengthOf, planOf, ratioOf, UNITS, type Units } from './measuring.ts'

export function GaugeDialog() {
  const host = useHost()
  const say = useWords()
  const [paper] = useState(() => lengthOf(host.frame.get().path?.points ?? []))
  const [unit, setUnit] = useState<Units>(() => planOf(host.frame.get()).unit)
  const [text, setText] = useState('')
  const ratio = ratioOf(paper, Number(text.trim().replace(',', '.')), unit)
  const close = () => host.frame.set({ dialog: null, path: null })
  const keep = () => {
    if (ratio === 0) return
    keepPlan(host, { ratio, unit })
    close()
    takeTool(host, 'distance')
  }
  return (
    <Dialog words={['How long is this really?', 'Wie lang ist das wirklich?']} submit={['Set the scale', 'Maßstab setzen']} error={text && ratio === 0 ? say(['Write a number, for example 4.50.', 'Schreib eine Zahl, zum Beispiel 4,50.']) : null} onClose={close} onSubmit={keep}>
      <label>
        <span>{say(['Real length', 'Wirkliche Länge'])}</span>
        <input type="text" inputMode="decimal" value={text} required onChange={(event) => setText(event.currentTarget.value)} />
      </label>
      <label>
        <span>{say(['Unit', 'Einheit'])}</span>
        <select value={unit} onChange={(event) => setUnit(event.currentTarget.value as Units)}>
          {Object.keys(UNITS).map((name) => (
            <option key={name}>{name}</option>
          ))}
        </select>
      </label>
      {ratio > 0 ? <p className="whole soft">{say([`That makes the scale 1 : ${ratio.toLocaleString('en', { maximumFractionDigits: 1 })}.`, `Das ergibt den Maßstab 1 : ${ratio.toLocaleString('de', { maximumFractionDigits: 1 })}.`])}</p> : null}
    </Dialog>
  )
}
