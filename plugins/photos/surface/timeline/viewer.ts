import { icon, type IconName } from '@a-cloud/ui/surface'
import { correctingOf, type Correcting } from '../correct/correcting.ts'
import type { Dates } from './dates.ts'
import { gesturesOn } from './gestures.ts'
import type { Pictures } from './pictures.ts'
import { isVideo, keyOf, make, type Area, type Cell, type Words } from './types.ts'
import { nameOf, wholes } from './whole.ts'

export type Viewer = {
  open: (index: number) => void
  close: () => void
  refresh: () => void
  arrived: () => void
  index: () => number | undefined
  shown: () => number | undefined
  move: (index: number) => void
  corrected: Correcting['done']
}

type Wiring = {
  surface: Area
  root: HTMLElement
  at: (index: number) => Cell | undefined
  total: () => number
  pictures: () => Pictures
  dates: () => Dates
  words: () => Words
  onWant: (index: number) => void
  onClose: (index: number) => void
  onFilm: (cell: Cell, video: HTMLVideoElement) => void
}

function button(name: IconName, label: string, act: () => void): HTMLButtonElement {
  const made = make('button', 'ac-icon-button', icon(name, { size: 20 }))
  made.type = 'button'
  made.title = label
  made.setAttribute('aria-label', label)
  made.addEventListener('click', act)
  return made
}

export function viewerOf(wiring: Wiring): Viewer {
  const { surface, root, at, words } = wiring
  let index: number | undefined
  let drawn = ''
  const whole = wholes(surface)
  const stage = make('div', 'stage')
  const title = make('div', 'title')
  const tools = make('div', 'tools')
  title.setAttribute('aria-live', 'polite')

  const correcting = correctingOf(surface, root, () => root.focus())
  const cell = () => (index === undefined ? undefined : at(index))
  const act = (type: string) => () => {
    const now = cell()
    if (now) surface.send(type, [now.id])
  }
  const go = (by: number) => {
    if (index === undefined) return
    const next = index + by
    if (next < 0 || next >= wiring.total()) return
    open(next)
  }
  const gestures = gesturesOn(stage, () => stage.querySelector('img.whole'), (swipe) => {
    if (swipe === 'close') close()
    else go(swipe === 'before' ? -1 : 1)
  })

  const cannot = async (now: Cell) => {
    const small = now.media === 'image/heic' ? await whole.small(now).catch(() => undefined) : undefined
    if (cell()?.id !== now.id) {
      if (small !== undefined) URL.revokeObjectURL(small)
      return
    }
    if (small !== undefined) {
      const picture = make('img', 'whole')
      Object.assign(picture, { alt: now.name, draggable: false, src: small })
      picture.addEventListener('load', () => URL.revokeObjectURL(small))
      stage.replaceChildren(picture, make('p', 'only-small', words().onlySmall))
      return
    }
    const preview = wiring.pictures().address(now)
    if (preview !== undefined && !isVideo(now)) {
      const picture = make('img', 'whole')
      Object.assign(picture, { alt: now.name, draggable: false, src: preview })
      stage.replaceChildren(picture, make('p', 'only-small', words().onlySmall))
      return
    }
    const box = make('div', 'cannot', make('strong', '', words().cannot), make('p', '', words().cannotHint))
    stage.querySelector('.whole, .cannot')?.remove()
    stage.append(box)
  }

  const show = async (now: Cell) => {
    const small = wiring.pictures().address(now)
    const first = make('img', 'first')
    if (small !== undefined) Object.assign(first, { src: small, alt: '' })
    stage.replaceChildren(...(small === undefined ? [] : [first]))
    gestures.reset()
    try {
      const address = await whole.get(now)
      if (cell()?.id !== now.id) return
      const element = isVideo(now) ? make('video', 'whole') : make('img', 'whole')
      if (element instanceof HTMLVideoElement) {
        Object.assign(element, { controls: true, playsInline: true })
        if (small === undefined) wiring.onFilm(now, element)
      } else Object.assign(element, { alt: now.name, draggable: false })
      element.addEventListener('error', () => void cannot(now))
      element.addEventListener(isVideo(now) ? 'loadedmetadata' : 'load', () => first.remove())
      element.src = address
      stage.append(element)
    } catch {
      void cannot(now)
    }
  }

  const ahead = () => {
    if (index === undefined) return
    for (const near of [at(index + 1), at(index - 1)]) if (near && !isVideo(near) && surface.files.includes(nameOf(near))) void whole.get(near).catch(() => undefined)
  }

  const head = (now: Cell) => {
    const { favourite, unfavourite, archive, unarchive, download, details, close: shut } = words()
    const star = button('star', now.favourite ? unfavourite : favourite, act(now.favourite ? 'unfavourite' : 'favourite'))
    star.setAttribute('aria-pressed', String(now.favourite))
    const hidden = surface.data.lens === 'archive'
    const save = button('download', download, () => void surface.download(nameOf(now)).catch(() => surface.send('failed')))
    title.replaceChildren(make('strong', '', wiring.dates().moment(now.taken)), make('span', '', now.name))
    const edit = correcting.can(now) ? [button('edit', words().correct, () => correcting.open(now))] : []
    tools.replaceChildren(star, ...edit, save, button(hidden ? 'inbox' : 'archive', hidden ? unarchive : archive, act(hidden ? 'unarchive' : 'archive')), button('list', details, act('details')), button('close', shut, close))
  }

  const refresh = () => {
    const now = cell()
    if (index === undefined) return
    if (index >= wiring.total()) return wiring.total() > 0 ? open(wiring.total() - 1) : close()
    if (!now) return
    const focused = tools.contains(document.activeElement) ? [...tools.children].indexOf(document.activeElement ?? tools) : undefined
    head(now)
    const again = focused === undefined ? undefined : tools.children[focused]
    if (again instanceof HTMLElement) again.focus()
    if (drawn === keyOf(now)) return
    drawn = keyOf(now)
    surface.send('seen', [now.id])
    void show(now)
  }

  function open(next: number) {
    if (next !== index) correcting.close()
    index = next
    wiring.onWant(next)
    if (root.hidden) {
      root.hidden = false
      surface.send('opened')
      root.focus()
    }
    refresh()
  }

  function close() {
    if (index === undefined) return
    const last = index
    correcting.close()
    index = undefined
    drawn = ''
    stage.replaceChildren()
    root.hidden = true
    surface.send('details', [])
    surface.send('closed')
    wiring.onClose(last)
  }

  const before = button('arrow-left', words().before, () => go(-1))
  const after = button('arrow-right', words().after, () => go(1))
  before.classList.add('before')
  after.classList.add('after')
  root.append(stage, make('header', 'bar', title, tools), before, after)
  root.tabIndex = -1
  root.setAttribute('role', 'dialog')
  root.setAttribute('aria-modal', 'true')
  addEventListener('keydown', (event) => {
    if (index === undefined || correcting.isOpen() || event.ctrlKey || event.metaKey || event.altKey || event.target instanceof HTMLVideoElement) return
    const now = cell()
    const keys: Readonly<Record<string, () => void>> = {
      ArrowLeft: () => go(-1),
      ArrowRight: () => go(1),
      Escape: close,
      '+': () => gestures.zoom(1.5),
      '-': () => gestures.zoom(1 / 1.5),
      f: act(now?.favourite ? 'unfavourite' : 'favourite'),
      a: act(surface.data.lens === 'archive' ? 'unarchive' : 'archive'),
      i: act('details'),
    }
    const press = keys[event.key]
    if (!press) return
    event.preventDefault()
    event.stopPropagation()
    press()
  })

  return {
    open,
    close,
    refresh,
    index: () => index,
    shown: () => cell()?.id,
    move: (next) => {
      index = next
    },
    arrived: () => {
      whole.arrived()
      ahead()
      refresh()
    },
    corrected: correcting.done,
  }
}
