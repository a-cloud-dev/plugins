import { useCallback, useEffect } from 'react'
import { useWords } from '../../core/words.ts'
import { endsWriting, ownKeys, useDraft } from '../draft.ts'
import { takeTool, useFrame, useHost, type Frame } from '../host.ts'
import { lookOf } from '../LookPicker.tsx'

type Started = NonNullable<Frame['writer']>

function useKept({ page, tool, box }: Started) {
  const { session, frame } = useHost()
  return (text: string) => {
    const { size, looks } = frame.get()
    const words = text.trimEnd()
    const look = lookOf(tool, looks)
    const area = [box[0], box[1], ...roomOf(words, size, box)]
    if (words && tool === 'text') return session.act({ on: 'comment', do: 'text', page, area, text: words, size, look: { ...look, width: 0 } })
    if (words && tool === 'type') return session.act({ on: 'form', do: 'type', page, area, text: words, size, look })
    if (words) return session.act({ on: 'content', do: 'addText', page, area, text: words, letters: { size, color: looks.text.color } })
    return null
  }
}

function roomOf(text: string, size: number, box: Started['box']): [number, number] {
  const lines = text.split('\n')
  return [Math.max(60, box[2], Math.max(...lines.map((line) => line.length)) * size * 0.56 + 12), Math.max(box[3], lines.length * size * 1.25 + 6)]
}

function Words({ writer, scale }: { writer: Started; scale: number }) {
  const host = useHost()
  const say = useWords()
  const { size, looks } = useFrame((frame) => frame)
  const { text, write, finish } = useDraft('', useKept(writer))
  const [wide, high] = roomOf(text, size, writer.box)
  const close = useCallback(() => void (host.frame.get().writer === writer && host.frame.set({ writer: null })), [host, writer])
  useEffect(() => close, [close])
  const leave = () => (finish(), close())
  return (
    <textarea
      className="writer"
      autoFocus
      aria-label={say(['Text', 'Text'])}
      style={{ left: writer.box[0] * scale, top: writer.box[1] * scale, width: wide * scale, height: high * scale, fontSize: size * scale, color: lookOf(writer.tool, looks).color }}
      value={text}
      onChange={(event) => write(event.currentTarget.value)}
      onBlur={leave}
      onKeyDown={(event) => {
        ownKeys(event)
        if (!endsWriting(event)) return
        event.preventDefault()
        leave()
        takeTool(host, 'select')
      }}
    />
  )
}

export function TextWriter({ page, scale }: { page: number; scale: number }) {
  const writer = useFrame((frame) => frame.writer)
  if (!writer || writer.page !== page || !['text', 'type', 'addText'].includes(writer.tool)) return null
  return <Words key={`${writer.tool} ${writer.box.join(' ')}`} writer={writer} scale={scale} />
}
