import { useRef, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { takeTool, useFrame, useHost } from '../host.ts'
import { lookOf } from '../LookPicker.tsx'

export function TextWriter({ page, scale }: { page: number; scale: number }) {
  const host = useHost()
  const say = useWords()
  const { writer, size, looks } = useFrame((frame) => frame)
  const [text, setText] = useState('')
  const done = useRef(false)
  if (!writer || writer.page !== page || !['text', 'type', 'addText'].includes(writer.tool)) return null
  const lines = text.split('\n')
  const wide = Math.max(60, writer.box[2], Math.max(...lines.map((line) => line.length)) * size * 0.56 + 12)
  const high = Math.max(writer.box[3], lines.length * size * 1.25 + 6)
  const area = [writer.box[0], writer.box[1], wide, high]
  const look = lookOf(writer.tool, looks)
  const keep = async () => {
    if (done.current) return
    done.current = true
    const words = text.trimEnd()
    if (words && writer.tool === 'text') await host.session.act({ on: 'comment', do: 'text', page, area, text: words, size, look: { ...look, width: 0 } })
    if (words && writer.tool === 'type') await host.session.act({ on: 'form', do: 'type', page, area, text: words, size, look })
    if (words && writer.tool === 'addText') await host.session.act({ on: 'content', do: 'addText', page, area, text: words, letters: { size, color: looks.text.color } })
    done.current = false
    setText('')
    host.frame.set({ writer: null })
  }
  return (
    <textarea
      className="writer"
      autoFocus
      aria-label={say(['Text', 'Text'])}
      style={{ left: area[0]! * scale, top: area[1]! * scale, width: wide * scale, height: high * scale, fontSize: size * scale, color: look.color }}
      value={text}
      onChange={(event) => setText(event.currentTarget.value)}
      onBlur={() => void keep()}
      onKeyDown={(event) => {
        event.stopPropagation()
        if (event.key === 'Escape') void keep().then(() => takeTool(host, 'select'))
      }}
    />
  )
}
