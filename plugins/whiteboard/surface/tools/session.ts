import { measurer } from '../draw/measure.ts'
import { Stage } from '../draw/stage.ts'
import { Page, type Area } from '../file/desk.ts'
import { Pictures } from '../file/pictures.ts'
import { FileShelf } from '../file/shelf.ts'
import { carriedOf, carriedText, withLeft, type Carried } from '../live/left.ts'
import { Room } from '../live/room.ts'
import { Store } from '../core/store.ts'
import { Board } from '../model/board.ts'
import type { Thing } from '../model/thing.ts'
import { Cheers, isSign } from './cheers.ts'
import { Clip } from './clip.ts'
import { noMarks, type Desk } from './desk.ts'
import { Editor } from './editor.ts'
import { Meeting } from './meeting.ts'
import { overlay } from './over.ts'
import { Peers } from './peers.ts'
import { Pointer } from './pointer.ts'
import { Talk } from './talk.ts'

export type Notice = 'kind' | 'size' | 'full' | 'sent' | 'much' | 'taken' | 'part' | 'frames' | 'making' | 'nothing' | 'missing' | 'unmade' | 'unopened' | 'bare' | 'long' | 'heavy' | 'votes'
export type Extra = { readonly notice: { readonly what: Notice; readonly nth: number; readonly name: string } | null; readonly following: string | null}

export type Session = {
  readonly area: Area
  readonly page: Page
  readonly board: Board
  readonly stage: Stage
  readonly editor: Editor
  readonly desk: Desk
  readonly room: Room
  readonly peers: Peers
  readonly pointer: Pointer
  readonly clip: Clip
  readonly pictures: Pictures
  readonly extra: Store<Extra>
  readonly talk: Talk
  readonly meeting: Meeting
  readonly cheers: Cheers
  readonly drawn: Set<() => void>
  readonly cheer: (sign: string) => void
  readonly tell: (what: Notice, name?: string) => void
  readonly copy: () => Promise<void>
  readonly again: () => void
  readonly follow: (key: string | null) => void
  readonly menu: { open: (event: MouseEvent) => void }
}

const token = (name: string): string => getComputedStyle(document.documentElement).getPropertyValue(name).trim()

function colours(): { of: (signal: string) => string; clear: () => void } {
  const known = new Map<string, string>()
  const probe = document.createElement('i')
  const of = (signal: string): string => {
    const found = known.get(signal)
    if (found) return found
    probe.style.color = `var(--signal-${signal})`
    document.body.append(probe)
    const colour = getComputedStyle(probe).color
    probe.remove()
    known.set(signal, colour)
    return colour
  }
  return { of, clear: () => known.clear() }
}

export async function begin(area: Area, host: HTMLElement, label: (thing: Thing) => string): Promise<Session> {
  const page = new Page(area)
  const measure = measurer()
  const board = new Board()
  const extra = new Store<Extra>({ notice: null, following: null })
  const tell = (what: Notice, name = ''): void => extra.set({ notice: { what, name, nth: (extra.get().notice?.nth ?? 0) + 1 } })
  const parts: { room: Room | null; peers: Peers | null } = { room: null, peers: null }
  const pictures = new Pictures(page, () => stage.again(), async () => void (await shelf.load().catch(() => undefined)))
  const shelf = new FileShelf(page, pictures, measure)
  const stage = new Stage({ host, board, measure, picture: pictures.get, label })
  const content = await shelf.first()
  const editor = new Editor({ board, stage, measure, me: area.data.person, onChange: () => parts.room?.soon() })
  const room = new Room({ join: (handlers) => area.live.join('file', area.data.file, handlers), shelf, board, onSignal: (from, data) => parts.peers?.hear(from, data), onEnd: () => editor.finish() }, content)
  const signals = colours()
  const peers = new Peers(room, stage, board, signals.of)
  Object.assign(parts, { room, peers })
  const desk: Desk = { editor, marks: noMarks(), preview: (things) => peers.lift(things), settle: () => peers.lift([]) }
  const clip = new Clip(editor, pictures, measure, { refused: tell })
  const follow = (key: string | null): void => {
    if (key === peers.following) return
    peers.followed(key)
    extra.set({ following: key })
  }
  peers.onFollowed = () => extra.set({ following: null })
  const talk = new Talk(area, editor)
  const meeting = new Meeting(area, editor)
  meeting.onMany = () => tell('votes')
  const cheers = new Cheers(stage)
  peers.onCheer = (name, sign, at) => cheers.show(name, sign, at)
  const cheer = (sign: string): void => {
    if (!isSign(sign)) return
    const at = editor.middle()
    peers.cheer(sign, at)
    cheers.show(area.data.person, sign, at)
  }
  const drawn = new Set<() => void>()
  const menu = { open: (_event: MouseEvent): void => undefined }
  const pointer = new Pointer(host, desk, {
    onPoint: (at) => {
      peers.point(at)
      clip.point(at)
    },
    onComment: (at) => {
      talk.begin(at)
      editor.used()
    },
    onMenu: (event) => menu.open(event),
    onPanned: () => follow(null),
    onTap: (id) => meeting.tapped(id),
  })
  const tint = (): { tint: string; paper: string } => ({ tint: token('--ring') || '#5e6ad2', paper: token('--background') || '#ffffff' })
  let tints = tint()
  const over = overlay(desk, peers, () => pointer.isTouch, () => tints)
  stage.over = (pen, view) => {
    over(pen, view)
    for (const run of drawn) run()
  }
  const look = (view: typeof stage.view): void => {
    editor.store.set({ view })
    peers.look()
  }
  stage.onView = look
  stage.dark = area.theme.dark
  area.onTheme(({ dark }) => {
    stage.dark = dark
    signals.clear()
    tints = tint()
    stage.again()
  })
  const copy = async (): Promise<void> => {
    editor.finish()
    editor.edit(null)
    const made = await shelf.copy(room.whole()).catch(() => null)
    if (!made) return tell('unmade')
    if (made.isBare) tell('bare')
    area.send('copy', made.upload)
  }
  const again = (): void => area.send('again', carriedText(room.rest(), room.whole().things))
  area.onMessage(({ type, data }) => {
    if (type === 'kept') room.kept()
    if (type !== 'carried') return
    room.bring(carriedOf(data).left)
    area.send('carried')
  })
  watching({ editor, room, tell, peers })
  editor.store.set({ writes: area.data.writable })
  return { area, page, board, stage, editor, desk, room, peers, pointer, clip, pictures, extra, talk, meeting, cheers, drawn, cheer, tell, copy, again, follow, menu }
}

export async function rescued(area: Area, { left, seen }: Carried): Promise<string | null> {
  const page = new Page(area)
  const shelf = new FileShelf(page, new Pictures(page, () => undefined, async () => undefined), measurer())
  const content = await shelf.first().catch(() => null)
  const made = await shelf.copy({ things: withLeft(content?.things ?? seen, left), meta: content?.meta ?? {} }).catch(() => null)
  return made && made.upload
}

function watching({ editor, room, tell, peers }: Pick<Session, 'editor' | 'room' | 'tell' | 'peers'>): void {
  let refused = 0
  let editing: string | null = null
  room.store.subscribe(() => {
    const { writes, refused: now, state, left } = room.store.get()
    if (now > refused && !left) tell('part')
    refused = now
    if ((room.isGreeted || state === 'closed') && state !== 'opening' && writes !== editor.state.writes) {
      editor.store.set({ writes })
      if (!writes) {
        editor.edit(null)
        editor.use('select')
      }
    }
  })
  editor.takenBy = (id) => peers.writerOf(id)
  editor.onTaken = (name) => tell('taken', name)
  editor.onLong = () => tell('long')
  editor.store.subscribe(() => {
    if (editor.state.editing === editing) return
    editing = editor.state.editing
    peers.writing(editing)
  })
  peers.look()
}

