import { useLayoutEffect, useRef, useState } from 'react'

const NEAR = 80

export type Start = { at: string | null; fresh: string | null }

export function useScroll(ids: string[], ownLast: boolean, start: Start, onTop: () => void) {
  const box = useRef<HTMLDivElement>(null)
  const anchor = useRef<{ id: string; top: number } | null>(null)
  const isDown = useRef(true)
  const lastTop = useRef(0)
  const [away, setAway] = useState(false)
  const find = (id: string) => box.current?.querySelector<HTMLElement>(`[data-id="${CSS.escape(id)}"]`) ?? null

  const remember = () => {
    const view = box.current
    if (!view) return
    const gap = view.scrollHeight - view.scrollTop - view.clientHeight
    isDown.current = gap < NEAR || (isDown.current && view.scrollTop >= lastTop.current)
    lastTop.current = view.scrollTop
    setAway(gap > view.clientHeight)
    const first = [...view.querySelectorAll<HTMLElement>('[data-id]')].find((one) => one.offsetTop + one.offsetHeight > view.scrollTop)
    anchor.current = first?.dataset.id ? { id: first.dataset.id, top: first.offsetTop - view.scrollTop } : null
  }
  const toEnd = () => {
    if (box.current) box.current.scrollTop = box.current.scrollHeight
    remember()
  }

  useLayoutEffect(() => {
    const view = box.current
    if (!view) return
    const target = start.at === null ? view.querySelector<HTMLElement>('.fresh') : find(start.at)
    const isAllSeen = start.at === null && target !== null && view.scrollHeight - target.offsetTop <= view.clientHeight
    view.scrollTop = target && !isAllSeen ? target.offsetTop - view.clientHeight / 3 : view.scrollHeight
    isDown.current = false
    remember()
    const resized = new ResizeObserver(() => {
      if (!isDown.current) return
      view.scrollTop = view.scrollHeight
      lastTop.current = view.scrollTop
    })
    resized.observe(view)
    if (view.firstElementChild) resized.observe(view.firstElementChild)
    return () => resized.disconnect()
  }, [start.at])

  const last = ids.at(-1)
  const seen = useRef(last)
  useLayoutEffect(() => {
    const view = box.current
    if (!view) return
    const isNew = seen.current !== last
    seen.current = last
    if (isDown.current || (isNew && ownLast)) return toEnd()
    const kept = anchor.current && find(anchor.current.id)
    if (kept && anchor.current) view.scrollTop = kept.offsetTop - anchor.current.top
  }, [ids[0], last, ids.length])

  const onScroll = () => {
    remember()
    if ((box.current?.scrollTop ?? 1000) < 400) onTop()
  }
  return { box, onScroll, toEnd, away }
}
