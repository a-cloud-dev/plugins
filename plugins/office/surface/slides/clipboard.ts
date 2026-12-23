import { useEffect, useRef, type ClipboardEvent } from 'react'
import { base64 } from '../ui/files.ts'
import type { SlidesSession } from './session.ts'

type Copied = { text: string; html?: string }

const SETTLED_MS = 120
const OWN = 'application/x-office-slides'

export async function insertPicture(session: SlidesSession, picture: File, place?: readonly number[]): Promise<void> {
  await session.run('insert.picture', { data: await base64(picture), name: picture.name || 'picture', ...(place ? { rect: place } : {}) })
}

export function useClipboard(session: SlidesSession, readOnly: boolean, slides: boolean) {
  const held = useRef<{ key: string; copied: Copied } | null>(null)
  const scope = slides ? { scope: 'slides' } : {}
  const key = () => {
    const { revision, slide, picked, shapes, text } = session.store.get().view
    return [revision, slide, picked.join(), shapes.map(({ id }) => id).join(), JSON.stringify(text?.marked)].join('|')
  }
  const prepare = async () => {
    const now = key()
    if (held.current?.key === now) return
    const copied = await session.engine.call<Copied | null>('prepared', slides).catch(() => null)
    if (copied) held.current = { key: now, copied }
  }
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null
    const later = () => {
      if (timer) clearTimeout(timer)
      timer = setTimeout(() => void prepare(), SETTLED_MS)
    }
    const free = session.onView(later)
    later()
    return () => {
      free()
      if (timer) clearTimeout(timer)
    }
  }, [session, slides])
  const put = (event: ClipboardEvent, cut: boolean) => {
    event.preventDefault()
    const { text, view } = { text: session.store.get().view.text, view: session.store.get().view }
    if (!slides && text ? text.empty : !slides && !view.shapes.length && !view.slides.length) return
    const copied = held.current?.key === key() ? held.current.copied : null
    event.clipboardData.setData('text/plain', copied?.text ?? '')
    if (copied?.html) event.clipboardData.setData('text/html', copied.html)
    event.clipboardData.setData(OWN, '1')
    void session.run(cut && !readOnly ? 'edit.cut' : 'edit.copy', scope)
  }
  const paste = (event: ClipboardEvent) => {
    event.preventDefault()
    if (readOnly) return
    const data = event.clipboardData
    if (data.types.includes(OWN)) return void session.run('edit.paste', scope)
    const pictures = [...data.files].filter((file) => file.type.startsWith('image/'))
    const text = data.getData('text/plain')
    const html = data.getData('text/html')
    if (text) void session.run('edit.paste', { text, ...(html ? { html } : {}) })
    else for (const picture of pictures) void insertPicture(session, picture)
  }
  return { put, paste }
}
