import { useEffect, useRef, type ClipboardEvent } from 'react'
import { base64 } from '../ui/files.ts'
import { speakerOf } from '../core/words.ts'
import { signPicture, type ChosenSign } from '../ui/SignSheet.tsx'
import type { SheetSession } from './session.ts'

type Copied = { text: string; html: string }

const SETTLED_MS = 140
const LARGE = 50_000
const SIGN = 48

export async function insertPicture(session: SheetSession, picture: Blob): Promise<void> {
  await session.run('insert.picture', { base64: await base64(picture), mime: picture.type })
}

export async function insertSign(session: SheetSession, { svg, words }: ChosenSign): Promise<void> {
  await session.run('insert.picture', { base64: await signPicture(svg), mime: 'image/png', width: SIGN, height: SIGN, alt: speakerOf(document.documentElement.lang)(words) })
}

export function useClipboard(session: SheetSession, readOnly: boolean) {
  const held = useRef<{ key: string; copied: Copied } | null>(null)
  const key = () => {
    const { revision, ranges, sheet } = session.store.get().view
    return `${revision}:${sheet}:${ranges.join('|')}`
  }
  const prepare = async () => {
    const now = key()
    if (held.current?.key === now) return
    const copied = await session.engine.call<Copied | null>('prepared')
    if (copied) held.current = { key: now, copied }
  }
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null
    const free = session.onView(({ ranges }) => {
      if (timer) clearTimeout(timer)
      const cells = ranges.reduce((sum, [top, left, bottom, right]) => sum + (bottom - top + 1) * (right - left + 1), 0)
      if (cells <= LARGE) timer = setTimeout(() => void prepare(), SETTLED_MS)
    })
    return () => {
      free()
      if (timer) clearTimeout(timer)
    }
  }, [session])
  const put = (event: ClipboardEvent, cut: boolean) => {
    event.preventDefault()
    if (held.current?.key === key()) {
      event.clipboardData.setData('text/plain', held.current.copied.text)
      if (held.current.copied.html) event.clipboardData.setData('text/html', held.current.copied.html)
    } else void prepare().then(() => held.current && navigator.clipboard?.writeText(held.current.copied.text).catch(() => undefined))
    void session.run(cut && !readOnly ? 'edit.cut' : 'edit.copy')
  }
  const paste = (event: ClipboardEvent) => {
    event.preventDefault()
    if (readOnly) return
    const picture = [...event.clipboardData.files].find((file) => file.type.startsWith('image/'))
    const text = event.clipboardData.getData('text/plain')
    const html = event.clipboardData.getData('text/html')
    if (text || html) void session.run('edit.paste', { text, ...(html ? { html } : {}) })
    else if (picture) void insertPicture(session, picture)
    else void session.run('edit.paste')
  }
  return { prepare, put, paste }
}
