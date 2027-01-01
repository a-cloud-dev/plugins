import { existsSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { beforeAll, describe, expect, test } from 'vitest'
import { SealedDesk } from '../surface/sealed/desk.ts'
import type { Event, Hall } from '../surface/sealed/state.ts'
import { bindsNew, bindsSeen } from '../surface/sealed/begun.ts'
import { Finder } from '../surface/sealed/finding.ts'
import { onDevice } from './testing/device.ts'
import { Home } from './testing/home.ts'

const assets = new URL('../surface/assets', import.meta.url).href
const isBuilt = existsSync(fileURLToPath(`${assets}/keys/keys_bg.wasm`))
const [ADA, BEN, MAL] = ['@ada:x.org', '@ben:x.org', '@mal:x.org'] as const
const hall = (...people: string[]): Hall => ({ me: ADA, room: '!quay:x.org', people: people.map((person) => ({ person, name: person.slice(1, 4) })) })

beforeAll(() => {
  Object.assign(globalThis, { location: { href: assets } })
  const { fetch } = globalThis
  globalThis.fetch = async (from, how) => (String(from).startsWith('file:') ? new Response(readFileSync(fileURLToPath(String(from))), { headers: { 'content-type': 'application/wasm' } }) : fetch(from, how))
})

async function seat(home: Home, person: string, store = onDevice()) {
  const desk = new SealedDesk({ store, ask: home.asks(person), assets, label: 'test' }, person)
  await desk.begin()
  return { desk, store }
}

async function swaps(home: Home) {
  const other = await seat(home, BEN)
  const kept = [home.identities.get(BEN), [...home.devices]] as const
  await other.desk.beginsAnew()
  home.rang(BEN)
  return kept
}

async function begun() {
  const home = new Home()
  const [ada, ben, mal] = [await seat(home, ADA), await seat(home, BEN), await seat(home, MAL)]
  await ada.desk.enters(hall(ADA, BEN))
  await ada.desk.says(hall(ADA, BEN), { msgtype: 'm.text', body: 'At nine' }, 'one')
  home.carried.length = 0
  return { home, ada, ben, mal }
}

const words = { msgtype: 'm.text', body: 'At ten' }

describe.skipIf(!isBuilt)('a server that lies', () => {
  test('naming a third person or another one gets nothing', async () => {
    const { home, ada } = await begun()
    for (const people of [[ADA, BEN, MAL], [ADA, MAL], [ADA]]) {
      await ada.desk.enters(hall(...people)).catch(() => undefined)
      await expect(ada.desk.says(hall(...people), words, `to ${people.length}`), people.join()).rejects.toThrow()
    }
    expect(home.sent).toHaveLength(1)
    expect(home.carried).toEqual([])
  })

  test('ending the device and swapping the other person sends nothing and signs nothing', async () => {
    const { home, ada } = await begun()
    home.ended.add(`${ADA} ${ada.desk.state.device}`)
    home.identities.delete(ADA)
    await swaps(home)
    await expect(ada.desk.says(hall(ADA, BEN), words, 'two')).rejects.toThrow()
    expect(ada.desk.state.stage).toBe('stranger')
    expect(home.identities.has(ADA)).toBe(false)
    expect(home.sent).toHaveLength(1)
    await expect(ada.desk.says(hall(ADA, BEN), words, 'two')).rejects.toThrow()
    expect(home.sent).toHaveLength(1)
  })

  test('what is known about a chat and its person outlives the keys, and only a yes changes it', async () => {
    const { home, ada } = await begun()
    home.ended.add(`${ADA} ${ada.desk.state.device}`)
    await swaps(home)
    await ada.desk.refresh()
    expect(ada.desk.state.stage).toBe('stranger')
    expect(await ada.desk.memory.partner('!quay:x.org')).toMatchObject({ person: BEN })
    await ada.desk.beginsAnew()
    expect(ada.desk.state.stage).toBe('ready')
    await ada.desk.enters(hall(ADA, BEN))
    const [other] = ada.desk.state.people.filter((one) => one.isOther)
    expect(other?.person).toBe(BEN)
    await expect(ada.desk.says(hall(ADA, BEN), words, 'three')).rejects.toThrow('otherIdentity')
    if (other) await ada.desk.accepts(other, hall(ADA, BEN))
    await ada.desk.says(hall(ADA, BEN), words, 'four')
    expect(home.sent).toHaveLength(2)
  })

  test('another person in the chat is written to only after a yes, and a namesake too', async () => {
    const { home, ada } = await begun()
    await ada.desk.enters(hall(ADA, MAL))
    expect(ada.desk.state.doubt).toMatchObject({ why: 'other', before: 'ben', now: { person: MAL } })
    await ada.desk.means(hall(ADA, MAL), { person: MAL, name: 'mal' })
    await ada.desk.says(hall(ADA, MAL), words, 'two')
    expect(home.sent).toHaveLength(2)
    const twin: Hall = { me: ADA, room: '!new:x.org', people: [{ person: ADA, name: 'ada' }, { person: '@zoe:x.org', name: 'ben' }] }
    await ada.desk.enters(twin)
    expect(ada.desk.state.doubt?.why).toBe('namesake')
  })

  test('an ended tab leaves alone what another tab has set up since', async () => {
    const { home, ada } = await begun()
    home.ended.add(`${ADA} ${ada.desk.state.device}`)
    const other = await seat(home, ADA, ada.store)
    const kept = [...ada.store.held.keys()].filter((name) => name.startsWith('keys/')).length
    await ada.desk.refresh()
    expect(ada.desk.state.device).toBe(other.desk.state.device)
    expect([...ada.store.held.keys()].filter((name) => name.startsWith('keys/')).length).toBeGreaterThanOrEqual(kept)
  })

  test('a store that was emptied signs nothing new without a yes', async () => {
    const { home, ada } = await begun()
    home.identities.delete(ADA)
    ada.store.why = 'emptied'
    await ada.desk.refresh()
    await ada.desk.startsOver()
    expect(ada.desk.state.stage).toBe('stranger')
    expect(home.identities.has(ADA)).toBe(false)
  })

  test('a message put in twice is told as repeated, the first one is not', async () => {
    const { home, ben } = await begun()
    const [first] = home.sent
    const event = (id: string): Event => ({ type: 'm.room.encrypted', event_id: id, sender: ADA, origin_server_ts: 1, room_id: '!quay:x.org', content: first?.content })
    await ben.desk.enters({ ...hall(ADA, BEN), me: BEN })
    await ben.desk.refresh()
    const once = await ben.desk.opens('!quay:x.org', [event('$event1')])
    const twice = await ben.desk.opens('!quay:x.org', [event('$event1'), event('$copy')])
    const trusts = [...once, ...twice].map(([id, one]) => [id, typeof one === 'object' ? one.trust : one])
    expect(trusts).toEqual([['$event1', 'vouched'], ['$event1', 'vouched'], ['$copy', 'repeated']])
  })

  test('a repeat is known by what it is, not by how its bytes are written', async () => {
    const { home, ben } = await begun()
    const content = home.sent[0]?.content ?? {}
    const bytes = atob(content.ciphertext)
    const framed = btoa(`${bytes.slice(0, 1)}\x78\x00${bytes.slice(1)}`).replace(/=+$/, '')
    const event = (id: string, more: Partial<Event> = {}): Event => ({ type: 'm.room.encrypted', event_id: id, sender: ADA, origin_server_ts: 1, room_id: '!quay:x.org', content, ...more })
    await ben.desk.enters({ ...hall(ADA, BEN), me: BEN })
    await ben.desk.refresh()
    const trustOf = async (one: Event) => {
      const opened = (await ben.desk.opens('!quay:x.org', [one])).get(one.event_id)
      return typeof opened === 'object' ? opened.trust : opened
    }
    expect(await trustOf(event('$event1'))).toBe('vouched')
    expect(await trustOf(event('$framed', { content: { ...content, ciphertext: framed } }))).toBe('repeated')
    expect(await trustOf(event('$event1', { origin_server_ts: 2 }))).toBe('repeated')
    expect(await trustOf(event('$event1'))).toBe('vouched')
  })

  test('the first message of a new chat goes to the one who was chosen or to nobody', async () => {
    const { home, ada } = await begun()
    await bindsNew(ada.desk.memory, 'pier', { person: BEN, name: 'ben' })
    const swapped: Hall = { ...hall(ADA, MAL), room: '!pier:x.org' }
    await ada.desk.enters(swapped)
    expect(ada.desk.state.doubt).toMatchObject({ why: 'other', before: 'ben', now: { person: MAL } })
    await expect(ada.desk.says(swapped, words, 'two')).rejects.toThrow('otherPerson')
    expect(home.sent).toHaveLength(1)
    await expect(bindsNew(ada.desk.memory, 'quay', { person: MAL, name: 'mal' })).rejects.toThrow('otherPerson')
    expect(await ada.desk.memory.sealedRooms()).toContain('pier')
  })

  test('a namesake that was chosen for a new chat is asked about all the same', async () => {
    const { ada } = await begun()
    await bindsNew(ada.desk.memory, 'pier', { person: MAL, name: 'ben' })
    const twin: Hall = { me: ADA, room: '!pier:x.org', people: [{ person: ADA, name: 'ada' }, { person: MAL, name: 'ben' }] }
    await ada.desk.enters(twin)
    expect(ada.desk.state.doubt?.why).toBe('namesake')
    await ada.desk.means(twin, { person: MAL, name: 'ben' })
    expect(ada.desk.state.doubt).toBeNull()
  })

  test('who was in a chat when it was first shown is remembered before its keys are there', async () => {
    const { ada } = await begun()
    await bindsSeen(ada.desk.memory, { ...hall(ADA, BEN), room: '!pier:x.org' })
    await bindsSeen(ada.desk.memory, { ...hall(ADA, MAL), room: '!pier:x.org' })
    expect(await ada.desk.memory.partner('!pier:x.org')).toMatchObject({ person: BEN })
  })

  test('found words carry the same mark as in the chat', async () => {
    const { home, ben } = await begun()
    const sealed = JSON.stringify(home.sent[0]?.content)
    const row = (id: string, cursor: number) => ({ id, cursor, person: 'ada', at: '2026-12-28T10:00:00Z', change: null, sealed })
    const all = [row('event1', 1), row('copy', 2)]
    const ask = async (path: string) => ({ ok: true, reason: '', value: { messages: path === '/sealed/changed' ? [] : all, before: null } })
    const mine = { ...hall(ADA, BEN), me: BEN }
    await ben.desk.enters(mine)
    await ben.desk.refresh()
    const finder = await Finder.open({ store: ben.store, desk: ben.desk, ask, hall: mine, room: 'quay' })
    expect((await finder.finds('nine')).map(({ id, mark }) => [id, mark])).toEqual([['copy', 'repeated'], ['event1', null]])
  })

  test('asks on until every found message of a heavy chat is there', async () => {
    const { home, ben } = await begun()
    const sealed = JSON.stringify(home.sent[0]?.content)
    const row = (id: string, cursor: number) => ({ id, cursor, person: 'ada', at: '2026-12-28T10:00:00Z', change: null, sealed })
    const asked: string[] = []
    const ask = async (path: string, input: object) => {
      const places = 'places' in input && Array.isArray(input.places) ? input.places : []
      if (path === '/sealed/found') asked.push(places.join())
      const answers: Record<string, object> = {
        '/sealed/changed': { messages: [], before: null },
        '/sealed/back': { messages: [row('event1', 1), row('copy', 2)], before: null },
        '/sealed/found': places.includes(1) ? { messages: [row('event1', 1)], before: '1' } : { messages: [row('copy', 2)], before: null },
      }
      return { ok: true, reason: '', value: answers[path] }
    }
    const mine = { ...hall(ADA, BEN), me: BEN }
    await ben.desk.enters(mine)
    await ben.desk.refresh()
    const finder = await Finder.open({ store: ben.store, desk: ben.desk, ask, hall: mine, room: 'quay' })
    expect((await finder.finds('nine')).map(({ id }) => id)).toEqual(['copy', 'event1'])
    expect(asked.at(-1)).toBe('2')
  })
})
