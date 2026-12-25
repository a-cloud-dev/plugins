import { Pentagon, Ruler, Scaling, Spline } from 'lucide-react'
import { useEffect, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { pickTool, useFrame, useHost, useMay } from '../host.ts'
import { keepPlan, ownPlan, planOf, RATIOS, UNITS, type Told, type Units } from '../measuring.ts'
import { PanelFrame } from './Panel.tsx'
import { ToolList, type Choice } from './ToolList.tsx'

const TOOLS: readonly Choice[] = [
  { tool: 'distance', words: ['Distance', 'Strecke'], icon: Ruler },
  { tool: 'perimeter', words: ['Several distances', 'Mehrere Strecken'], icon: Spline },
  { tool: 'area', words: ['Area', 'Fläche'], icon: Pentagon },
]

const OWN = 'own'

function OwnScale() {
  const host = useHost()
  const say = useWords()
  const page = useFrame((frame) => frame.page)
  const habits = useFrame((frame) => frame.habits)
  const [told, setTold] = useState<Told>(null)
  useEffect(() => {
    let gone = false
    void host.session.ready().then(async (is) => {
      const answer = is ? await host.session.ask<Told>({ ask: 'gauge', page }) : null
      if (!gone) setTold(answer)
    })
    return () => void (gone = true)
  }, [host, page])
  const own = ownPlan(told, planOf({ habits }))
  if (!own) return null
  const scale = own.ratio.toLocaleString(say(['en', 'de']), { maximumFractionDigits: 2 })
  return (
    <div className="own-scale" role="status">
      <p>{say([`This plan names its own scale: 1 : ${scale} in ${own.unit}.`, `Dieser Plan nennt selbst einen Maßstab: 1 : ${scale} in ${own.unit}.`])}</p>
      <button type="button" onClick={() => keepPlan(host, own)}>
        {say(['Use it', 'Übernehmen'])}
      </button>
    </div>
  )
}

export function MeasurePanel() {
  const host = useHost()
  const say = useWords()
  const may = useMay('comment')
  const habits = useFrame((frame) => frame.habits)
  const tool = useFrame((frame) => frame.tool)
  const plan = planOf({ habits })
  const known = RATIOS.includes(plan.ratio)
  const locale = say(['en', 'de'])
  return (
    <PanelFrame words={['Measure', 'Messen']}>
      <ToolList label={['What to measure', 'Was gemessen wird']} choices={TOOLS} off={!may} />
      <section className="format plan" aria-label={say(['Scale', 'Maßstab'])}>
        <h3>{say(['Scale of the plan', 'Maßstab des Plans'])}</h3>
        <OwnScale />
        <div className="pairs">
          <label>
            <span>{say(['Scale', 'Maßstab'])}</span>
            <select value={known ? plan.ratio : OWN} onChange={({ currentTarget: { value } }) => value !== OWN && keepPlan(host, { ratio: Number(value) })}>
              {RATIOS.map((ratio) => (
                <option key={ratio} value={ratio}>
                  {`1 : ${ratio.toLocaleString(locale)}`}
                </option>
              ))}
              {known ? null : <option value={OWN}>{`1 : ${plan.ratio.toLocaleString(locale, { maximumFractionDigits: 2 })}`}</option>}
            </select>
          </label>
          <label>
            <span>{say(['Unit', 'Einheit'])}</span>
            <select value={plan.unit} onChange={(event) => keepPlan(host, { unit: event.currentTarget.value as Units })}>
              {Object.keys(UNITS).map((unit) => (
                <option key={unit}>{unit}</option>
              ))}
            </select>
          </label>
          <label>
            <span>{say(['Decimals', 'Nachkommastellen'])}</span>
            <select value={plan.places} onChange={(event) => keepPlan(host, { places: Number(event.currentTarget.value) })}>
              {[0, 1, 2, 3, 4].map((places) => (
                <option key={places}>{places}</option>
              ))}
            </select>
          </label>
        </div>
        <button type="button" className="known" aria-pressed={tool === 'gauge'} disabled={!may} onClick={() => pickTool(host, tool === 'gauge' ? 'select' : 'gauge')}>
          <Scaling size={18} strokeWidth={1.75} aria-hidden />
          {say(['Take it from a known distance', 'Aus bekannter Strecke ermitteln'])}
        </button>
        <label className="check">
          <input type="checkbox" checked={plan.snap} onChange={(event) => keepPlan(host, { snap: event.currentTarget.checked })} />
          {say(['Jump to lines and corners', 'An Linien und Ecken einrasten'])}
        </label>
        <p className="soft">{tool === 'perimeter' || tool === 'area' ? say(['Click the corners. A double click or Enter finishes, Backspace takes one back.', 'Klick die Ecken an. Doppelklick oder Enter beendet, die Rücktaste nimmt eine zurück.']) : say(['Click the start and the end. Shift keeps the line straight.', 'Klick Anfang und Ende an. Mit Umschalt bleibt die Linie gerade.'])}</p>
      </section>
    </PanelFrame>
  )
}
