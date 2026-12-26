import { useEffect, useRef } from 'react'
import type { Model } from '../model.ts'
import { useShow } from './run.ts'

export function Preview({ model, from, onDone }: { model: Model; from: number; onDone: () => void }) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const { told, step } = useShow(model.session, from, canvas, onDone)
  const calm = told !== null && !told.busy
  useEffect(() => {
    if (!calm || !told) return
    const over = told.ended || told.slide !== from || told.step >= told.steps
    const timer = setTimeout(() => (over ? onDone() : void step('next')), 250)
    return () => clearTimeout(timer)
  }, [calm, told?.step, told?.slide])
  useEffect(() => {
    addEventListener('pointerdown', onDone, true)
    return () => removeEventListener('pointerdown', onDone, true)
  }, [])
  return (
    <div className="preview">
      <canvas ref={canvas} aria-hidden />
    </div>
  )
}
