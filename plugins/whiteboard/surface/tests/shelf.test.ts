import { describe, expect, it } from 'vitest'
import type { Opened, Paged } from '../file/desk.ts'
import { Pictures } from '../file/pictures.ts'
import { opened } from '../file/read.ts'
import { FileShelf } from '../file/shelf.ts'
import { written } from '../file/write.ts'
import type { Thing } from '../model/thing.ts'
import { box, Drive, Hall, sit, until } from './stand.ts'

const measure = (text: string, size: number): number => text.length * size * 0.5
const URL_OF = 'data:image/png;base64,AAAA'
const note = box('note')
const picture = (key: string): Thing => box(`of${key}`, { kind: 'picture', picture: key })
const textOf = (things: readonly Thing[], keys: readonly string[]): string => {
  const { start, end } = written(things, {}, new Map(keys.map((key) => [key, URL_OF])), measure)
  return start + end
}

class Cloud {
  version = 1
  text: string
  told: Record<string, unknown>[] = []
  private uploads = new Map<string, Blob>()

  constructor(things: readonly Thing[], keys: readonly string[] = []) {
    this.text = textOf(things, keys)
  }

  readonly page: Paged = {
    area: {
      data: { file: '1', name: 'Fair', version: '1', writable: true, person: 'Ada', me: '1', pictures: [], template: null } satisfies Opened,
      files: ['content'],
      upload: async (_name, blob) => {
        const id = `u${this.uploads.size}`
        this.uploads.set(id, blob)
        return id
      },
    },
    file: async () => new TextEncoder().encode(this.text).buffer,
    ask: async (what, data = {}) => {
      if (what === 'fresh') return { version: String(this.version) }
      this.told.push(data)
      if (data.version !== String(this.version)) return { outcome: 'conflict' }
      const sent = await this.uploads.get(Array.isArray(data.uploads) ? String(data.uploads[0]) : '')?.text()
      this.text = typeof data.kept === 'number' ? new TextDecoder().decode(new TextEncoder().encode(this.text).slice(0, data.kept)) + sent : String(sent)
      this.version += 1
      return { outcome: 'saved', version: String(this.version) }
    },
  }
}

function open(cloud: Cloud) {
  const pictures: Pictures = new Pictures(cloud.page, () => undefined, async () => void (await shelf.load()))
  const shelf: FileShelf = new FileShelf(cloud.page, pictures, measure)
  return { pictures, shelf }
}

describe('a board with pictures', () => {
  it('is not saved while a picture is missing, and is as soon as it is there', async () => {
    const cloud = new Cloud([note])
    const { pictures, shelf } = open(cloud)
    const { version } = await shelf.first()
    const things = [note, picture('p1')]

    const early = await shelf.store({ things, meta: {} }, version)
    const untouched = cloud.told.length
    pictures.take(new Map([['p1', URL_OF]]))
    const late = await shelf.store({ things, meta: {} }, version)

    expect([early.outcome, untouched, late.outcome]).toEqual(['missing', 0, 'saved'])
    expect(cloud.told).toMatchObject([{ pictures: ['p1'], missing: [] }])
    expect(opened(cloud.text).pictures.get('p1')).toBe(URL_OF)
  })

  it('takes a missing picture from the file when somebody else saved it there', async () => {
    const cloud = new Cloud([note])
    const { shelf, pictures } = open(cloud)
    await shelf.first()
    cloud.text = textOf([note, picture('p1')], ['p1'])
    cloud.version = 2

    const { outcome } = await shelf.store({ things: [note, picture('p1')], meta: {} }, '2')

    expect(outcome).toBe('saved')
    expect(pictures.urls.get('p1')).toBe(URL_OF)
  })

  it('can be saved though its file came without a picture', async () => {
    const cloud = new Cloud([picture('lost')])
    const { shelf } = open(cloud)
    const { version } = await shelf.first()

    const first = await shelf.store({ things: [picture('lost'), note], meta: {} }, version)
    const second = await shelf.store({ things: [picture('lost'), picture('new')], meta: {} }, String(first.version))

    expect([first.outcome, second.outcome]).toEqual(['saved', 'missing'])
    expect(cloud.told).toMatchObject([{ pictures: [], missing: ['lost'] }])
  })
})

describe('a picture its file came without', () => {
  it('stops no save when it was deleted, saved and brought back by undo', async () => {
    const cloud = new Cloud([picture('lost'), note])
    const { shelf } = open(cloud)
    const { version } = await shelf.first()
    const gone = await shelf.store({ things: [note], meta: {} }, version)
    const back = await shelf.store({ things: [note, picture('lost')], meta: {} }, String(gone.version))
    expect([gone.outcome, back.outcome]).toEqual(['saved', 'saved'])
  })
})

describe('what the bar says', () => {
  it('is never "saved" while a picture is missing', async () => {
    const drive = new Drive()
    const { store } = drive.shelf
    let isThere = false
    Object.assign(drive.shelf, { store: async (...given: Parameters<typeof store>) => (isThere ? store(...given) : { outcome: 'missing', version: null }) })
    const { room, change } = await sit(new Hall(), drive, '1')
    await until(() => room.store.get().state === 'open')
    change(new Map([['ofp1', { kind: 'new', thing: picture('p1') }]]))

    await until(() => room.store.get().saved === 'missing')
    isThere = true
    await until(() => room.store.get().saved === 'saved')

    expect(drive.things.map(({ id }) => id)).toEqual(['ofp1'])
    room.stop()
  })
})
