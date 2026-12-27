import type { MouseEvent } from 'react'
import { choose, type Choice } from '../core/menu.ts'
import { speakerOf, useWords } from '../core/words.ts'
import { spotOf } from './gesture.ts'
import { mayNow, openRail, takeTool, useHost, type Host } from './host.ts'
import { removeComment } from './layers/Annotations.tsx'
import { markChosen, noteOnChosen } from './layers/Marks.tsx'
import type { Box, Chosen, Comment, Link, Spot } from './model.ts'
import { place } from './strokes.ts'

const UNSEEN = new Set(['Popup', 'Link', 'Widget'])
const LONGEST = 24

const within = ([left, top, width, height]: Box, { x, y }: Spot): boolean => x >= left && x <= left + width && y >= top && y <= top + height

export function under(spot: Spot | null, comments: readonly Comment[], links: readonly Link[]): { comment: Comment | undefined; link: Link | undefined } {
  if (!spot) return { comment: undefined, link: undefined }
  const size = ({ box }: Comment) => box[2] * box[3]
  const comment = comments.filter((held) => held.page === spot.page && !held.answers && !UNSEEN.has(held.kind) && within(held.box, spot)).sort((a, b) => size(a) - size(b))[0]
  return { comment, link: links.find((held) => held.page === spot.page && held.boxes.some((box) => within(box, spot))) }
}

function copied(text: string): void {
  const give = (event: ClipboardEvent) => {
    event.preventDefault()
    event.stopImmediatePropagation()
    event.clipboardData?.setData('text/plain', text)
  }
  addEventListener('copy', give, { capture: true, once: true })
  document.execCommand('copy')
  removeEventListener('copy', give, { capture: true })
}

function forText(host: Host, chosen: Chosen): Choice[] {
  const allows = host.session.store.get().view.state?.allows
  const words = chosen.text.replace(/\s+/g, ' ').trim()
  const short = words.length > LONGEST ? `${words.slice(0, LONGEST)}…` : words
  const marks: Choice[] = [
    { icon: 'highlighter', words: ['Highlight', 'Hervorheben'], run: () => markChosen(host, 'highlight') },
    { icon: 'underline', words: ['Underline', 'Unterstreichen'], run: () => markChosen(host, 'underline') },
    { icon: 'strikethrough', words: ['Strike through', 'Durchstreichen'], run: () => markChosen(host, 'strike') },
    { icon: 'comment', words: ['Comment', 'Kommentieren'], run: () => noteOnChosen(host) },
  ]
  return [
    ...((allows?.copy ?? true) ? [{ icon: 'copy', words: ['Copy', 'Kopieren'], run: () => copied(chosen.text) } satisfies Choice] : []),
    ...(mayNow(host, 'comment') ? marks : []),
    { icon: 'search', words: [`Search for “${short}”`, `„${short}“ suchen`], run: () => host.frame.set({ search: { ...host.frame.get().search, open: true, words } }) },
  ]
}

function forThing(host: Host, spot: Spot | null): Choice[] {
  const { comments, links } = host.session.store.get().view
  const { comment, link } = under(spot, comments, links)
  const url = link && 'url' in link.to ? link.to.url : null
  const address: Choice[] = url === null ? [] : [{ icon: 'link', words: ['Copy the address', 'Adresse kopieren'], run: () => copied(url) }]
  if (!comment || !mayNow(host, 'comment')) return address
  const write = () => {
    host.frame.set({ comment: { page: comment.page, index: comment.index }, writing: 'text' })
    openRail(host, 'comments')
  }
  return [...address, { icon: 'comment', words: ['Write a comment', 'Kommentar schreiben'], run: write }, { icon: 'trash', words: ['Delete', 'Löschen'], danger: true, run: () => removeComment(host, comment) }]
}

function forPlace(host: Host, spot: Spot): Choice[] {
  const put = (tool: 'note' | 'text') => () => {
    takeTool(host, tool)
    return place(host, tool, spot)
  }
  return [
    { icon: 'comment', words: ['Comment here', 'Hier kommentieren'], run: put('note') },
    { icon: 'text-box', words: ['Text here', 'Text hier einfügen'], run: put('text') },
  ]
}

function forPage(host: Host, spot: Spot | null): Choice[] {
  const { session, frame } = host
  const { bookmarks, state } = session.store.get().view
  const here = spot?.page ?? frame.get().page
  const mark = async () => {
    if ((await session.act({ on: 'file', do: 'addBookmark', index: bookmarks.length, title: speakerOf(host.surface.theme.locale)([`Page ${here + 1}`, `Seite ${here + 1}`]), page: here }))?.changed) openRail(host, 'bookmarks')
  }
  const own: Choice[] = [
    ...(spot && mayNow(host, 'comment') ? forPlace(host, spot) : []),
    ...(mayNow(host, 'change') ? [{ icon: 'bookmark', words: ['Bookmark this page', 'Lesezeichen für diese Seite'], run: mark } satisfies Choice] : []),
    ...(mayNow(host, 'arrange') ? [turning(host, here)] : []),
  ]
  return [
    ...(frame.get().reading ? [] : own),
    ...((state?.allows.print ?? true) ? [{ icon: 'print', words: ['Print', 'Drucken'], run: host.print } satisfies Choice] : []),
    { icon: 'file', words: ['Properties', 'Eigenschaften'], run: () => frame.set({ dialog: 'about' }) },
  ]
}

export const turning = ({ session }: Host, page: number): Choice => ({ icon: 'redo', words: ['Rotate this page', 'Diese Seite drehen'], run: () => session.act({ on: 'sheet', do: 'turn', pages: [page], by: 90 }) })

export function choicesHere(host: Host, spot: Spot | null): Choice[][] {
  const { chosen } = host.session.store.get()
  return chosen ? [forText(host, chosen)] : [forThing(host, spot), forPage(host, spot)]
}

export function useContextMenu(): (event: MouseEvent<HTMLDivElement>) => void {
  const host = useHost()
  const say = useWords()
  return (event) => {
    const native = event.nativeEvent as PointerEvent
    if (native.pointerType === 'touch' || (event.target as Element).closest('input, textarea, select, .popup')) return
    event.preventDefault()
    const spot = spotOf(event.currentTarget, event, host)
    void choose({ menu: host.surface.menu, say, at: native, words: ['What to do here', 'Was hier möglich ist'] }, choicesHere(host, spot))
  }
}
