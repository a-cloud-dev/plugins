import { avatarLook } from '@a-cloud/ui/surface'
import { fontOf } from '../draw/measure.ts'
import type { Pen } from '../draw/paint.ts'
import type { Stage } from '../draw/stage.ts'
import { fitted, part, rectToScreen, toScreen, type View } from '../draw/view.ts'
import type { Room } from '../live/room.ts'
import type { Board } from '../model/board.ts'
import { isRecord, numberOf, parsed, patchOf, slim, thingOf } from '../model/check.ts'
import { bounds, type Point, type Rect } from '../model/geometry.ts'
import { isSign } from './cheers.ts'
import { thinned, type Plain, type Thing } from '../model/thing.ts'

type Peer = { name: string; colour: string; at: Point | null; aim: Point | null; view: Rect | null; edits: string | null; lifted: Map<string, Thing>; heard: number; until: number; cheer: number }
type Shape = { readonly p: readonly number[] | null; readonly v: readonly number[]; readonly l: readonly Plain[] | null; e: string | null; readonly r?: readonly [string, number, number, number] }

const MOST_BYTES = 3600
const STILL_MS = 12_000
const AFTER_MS = 800
const EVERY_MS = 90
const CHEER_MS = 3000
const KEYS = ['x', 'y', 'w', 'h', 'angle', 'points', 'size', 'opacity', 'fixed', 'start', 'end']

const size = (value: unknown): number => new TextEncoder().encode(JSON.stringify(value)).length

export function preview(things: readonly Thing[], find: (id: string) => Thing | undefined): readonly Plain[] | null {
  const parts = things.map((thing): Plain => {
    if (!find(thing.id)) return slim({ ...thing, points: thinned(thing.points, 220) })
    return { id: thing.id, ...Object.fromEntries(Object.entries(slim({ ...thing, points: thinned(thing.points, 220) })).filter(([key]) => KEYS.includes(key))) }
  })
  return size(parts) <= MOST_BYTES ? parts : null
}

export class Peers {
  following: string | null = null
  onFollowed: () => void = () => undefined
  onCheer: (name: string, sign: string, at: Point) => void = () => undefined
  private peers = new Map<string, Peer>()
  private mine: Shape = { p: null, v: [], l: null, e: null }
  private last = ''
  private isTelling = false
  private there: ReadonlySet<string> = new Set()
  private timer: ReturnType<typeof setTimeout> | null = null
  private own: readonly Thing[] = []

  constructor(private room: Room, private stage: Stage, private board: Board, private colourOf: (signal: string) => string) {
    board.subscribe(({ ids }) => ids && this.arrived(ids))
    room.members.store.subscribe(() => this.gone())
  }

  point(at: Point | null): void {
    this.mine = { ...this.mine, p: at && [Math.round(at.x), Math.round(at.y)] }
    this.tell()
  }

  look(): void {
    const { x, y, w, h } = part(this.stage.view, this.stage.w, this.stage.h)
    this.mine = { ...this.mine, v: [x, y, w, h].map(Math.round) }
    this.tell()
  }

  writing(id: string | null): void {
    this.mine = { ...this.mine, e: id }
    this.tell()
  }

  cheer(sign: string, { x, y }: Point): void {
    const cheer = [sign, Math.round(x), Math.round(y), Date.now()] as const
    this.mine = { ...this.mine, r: cheer }
    this.tell()
    setTimeout(() => {
      if (this.mine.r !== cheer) return
      const { r: _, ...rest } = this.mine
      this.mine = rest
    }, CHEER_MS)
  }

  private cheered(peer: Peer, told: unknown): void {
    if (!Array.isArray(told) || !isSign(told[0])) return
    const nth = numberOf(told[3])
    if (nth === peer.cheer) return
    peer.cheer = nth
    this.onCheer(peer.name, told[0], { x: numberOf(told[1]), y: numberOf(told[2]) })
  }

  writerOf(id: string): string | null {
    for (const { edits, name } of this.peers.values()) if (edits === id) return name
    return null
  }

  lift(things: readonly Thing[]): void {
    this.own = things
    this.mine = { ...this.mine, l: things.length > 0 ? preview(things, this.board.get) : null }
    this.relift()
    this.tell()
  }

  hear(from: string, told: unknown): void {
    const member = this.room.members.others.find((one) => one.member === from)
    const data = typeof told === 'string' ? parsed(told) : null
    if (!member || !isRecord(data)) return
    const known = this.peers.get(from)
    const peer: Peer = known ?? { name: member.name, colour: this.colourOf(avatarLook(member.name).signal), at: null, aim: null, view: null, edits: null, lifted: new Map(), heard: 0, until: 0, cheer: 0 }
    peer.heard = Date.now()
    if (Array.isArray(data.p)) {
      peer.aim = { x: numberOf(data.p[0]), y: numberOf(data.p[1]) }
      peer.at ??= peer.aim
    } else peer.at = peer.aim = null
    if (Array.isArray(data.v) && data.v.length === 4) peer.view = { x: numberOf(data.v[0]), y: numberOf(data.v[1]), w: numberOf(data.v[2], 1), h: numberOf(data.v[3], 1) }
    peer.edits = member.writes && typeof data.e === 'string' ? data.e : null
    this.peers.set(from, peer)
    this.cheered(peer, data.r)
    if (member.writes && Array.isArray(data.l)) {
      peer.lifted = new Map(data.l.slice(0, 200).flatMap((raw: unknown) => this.raised(raw)))
      peer.until = Infinity
      this.relift()
    } else if (peer.until === Infinity) {
      peer.until = Date.now() + AFTER_MS
      setTimeout(() => this.lapse(peer), AFTER_MS + 20)
    }
    if (member.key === this.following) this.follow(peer)
    this.stage.soon()
  }

  private raised(raw: unknown): [string, Thing][] {
    const id = isRecord(raw) && typeof raw.id === 'string' ? raw.id : ''
    const known = this.board.get(id)
    const thing = known ? { ...known, ...patchOf(raw) } : thingOf(raw)
    return thing ? [[id, thing]] : []
  }

  private lapse(peer: Peer): void {
    if (peer.until > Date.now() || peer.lifted.size === 0) return
    peer.lifted = new Map()
    this.relift()
  }

  private arrived(ids: ReadonlySet<string>): void {
    let isChanged = false
    for (const peer of this.peers.values()) {
      if (peer.until === Infinity) continue
      for (const id of ids) isChanged = peer.lifted.delete(id) || isChanged
    }
    if (isChanged) this.relift()
  }

  private relift(): void {
    const all = new Map<string, Thing>()
    for (const { lifted } of this.peers.values()) for (const [id, thing] of lifted) all.set(id, thing)
    for (const thing of this.own) all.set(thing.id, thing)
    this.stage.lift(all)
  }

  private follow({ view }: Peer): void {
    if (!view) return
    this.stage.look(fitted(view, this.stage.w, this.stage.h, 0, 8))
  }

  followed(key: string | null): void {
    this.following = key
    const member = this.room.members.others.find((one) => one.key === key)
    const peer = member && this.peers.get(member.member)
    if (peer) this.follow(peer)
  }

  private gone(): void {
    const there = new Set(this.room.members.others.map(({ member }) => member))
    if ([...there].some((id) => !this.there.has(id))) this.last = ''
    this.there = there
    for (const id of this.peers.keys()) if (!there.has(id)) this.peers.delete(id)
    if (this.following && !this.room.members.others.some(({ key }) => key === this.following)) {
      this.following = null
      this.onFollowed()
    }
    this.relift()
    this.tell()
  }

  private tell(): void {
    const { others, windows } = this.room.members
    if (others.length === 0) return
    this.timer ??= setTimeout(() => {
      this.timer = null
      if (!this.isTelling) void this.say()
    }, this.room.members.apart(EVERY_MS) * windows)
  }

  private async say(): Promise<void> {
    const text = JSON.stringify(this.mine)
    if (text === this.last || this.room.store.get().state !== 'open') return
    this.last = text
    this.isTelling = true
    await this.room.live?.signal(text).catch(() => (this.last = ''))
    this.isTelling = false
    if (JSON.stringify(this.mine) !== text) this.tell()
  }

  under(pen: Pen, view: View): void {
    pen.lineWidth = 1.5
    for (const { lifted, colour } of this.peers.values()) {
      pen.strokeStyle = colour
      for (const thing of [...lifted.values()].slice(0, 60)) {
        if (!this.board.get(thing.id)) continue
        const { x, y, w, h } = rectToScreen(bounds(thing, this.stage.find), view)
        pen.strokeRect(x - 2, y - 2, w + 4, h + 4)
      }
    }
  }

  over(pen: Pen, view: View): void {
    let isMoving = false
    const pull = this.room.members.others.length > 6 ? 0.15 : 0.35
    for (const peer of this.peers.values()) {
      if (!peer.at || !peer.aim || Date.now() - peer.heard > STILL_MS) continue
      const [dx, dy] = [peer.aim.x - peer.at.x, peer.aim.y - peer.at.y]
      const isNear = Math.hypot(dx, dy) * view.zoom < 0.5
      peer.at = isNear ? peer.aim : { x: peer.at.x + dx * pull, y: peer.at.y + dy * pull }
      isMoving ||= !isNear
      arrow(pen, toScreen(peer.at, view), peer)
    }
    if (isMoving) this.stage.soon()
  }
}

function arrow(pen: Pen, { x, y }: Point, { colour, name }: Peer): void {
  pen.beginPath()
  pen.moveTo(x, y)
  pen.lineTo(x + 4.5, y + 16)
  pen.lineTo(x + 8, y + 9.5)
  pen.lineTo(x + 15, y + 7.5)
  pen.closePath()
  pen.fillStyle = colour
  pen.strokeStyle = '#ffffff'
  pen.lineWidth = 1.5
  pen.lineJoin = 'round'
  pen.stroke()
  pen.fill()
  pen.font = fontOf(12, false, 500)
  pen.textAlign = 'left'
  pen.textBaseline = 'middle'
  const wide = Math.min(160, pen.measureText(name).width)
  pen.beginPath()
  pen.roundRect(x + 12, y + 15, wide + 12, 20, 6)
  pen.fill()
  pen.fillStyle = '#ffffff'
  pen.fillText(name, x + 18, y + 25.5, 160)
}
