import { Minus, Plus } from 'lucide-react'
import { useWords } from '../core/words.ts'

export const ZOOM = { least: 0.1, most: 5 }

export const clampZoom = (zoom: number): number => Math.min(ZOOM.most, Math.max(ZOOM.least, Math.round(zoom * 100) / 100))

const toSlider = (zoom: number): number => (zoom <= 1 ? ((zoom - ZOOM.least) / (1 - ZOOM.least)) * 50 : 50 + ((zoom - 1) / (ZOOM.most - 1)) * 50)
const fromSlider = (at: number): number => (at <= 50 ? ZOOM.least + (at / 50) * (1 - ZOOM.least) : 1 + ((at - 50) / 50) * (ZOOM.most - 1))

export function Zoom({ zoom, onZoom }: { zoom: number; onZoom: (zoom: number) => void }) {
  const say = useWords()
  const by = (step: number) => onZoom(clampZoom(Math.round(zoom * 10 + step) / 10))
  return (
    <div className="zoom">
      <button type="button" aria-label={say(['Zoom out', 'Verkleinern'])} onClick={() => by(-1)}>
        <Minus size={14} aria-hidden />
      </button>
      <input type="range" min={0} max={100} value={toSlider(zoom)} aria-label={say(['Zoom', 'Zoom'])} aria-valuetext={`${Math.round(zoom * 100)} %`} onChange={(event) => onZoom(clampZoom(fromSlider(Number(event.currentTarget.value))))} />
      <button type="button" aria-label={say(['Zoom in', 'Vergrößern'])} onClick={() => by(1)}>
        <Plus size={14} aria-hidden />
      </button>
      <button type="button" className="percent" title={say(['Back to 100 %', 'Zurück auf 100 %'])} onClick={() => onZoom(1)}>
        {Math.round(zoom * 100)} %
      </button>
    </div>
  )
}
