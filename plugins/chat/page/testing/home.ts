import type { Ask } from '../../surface/sealed/post.ts'

type Json = Record<string, any>
type Wanted = { device: string; method: string; path: string; body: Json }

const placed = (person: string, device: string): string => `${person} ${device}`

export class Home {
  readonly devices = new Map<string, Json>()
  readonly identities = new Map<string, Json>()
  readonly notes = new Map<string, unknown>()
  readonly sent: { id: string; person: string; room: string; content: Json }[] = []
  readonly carried: { to: string; content: Json }[] = []
  readonly ended = new Set<string>()
  private readonly spare = new Map<string, [string, unknown][]>()
  private readonly waiting = new Map<string, unknown[]>()
  private readonly rings = new Map<string, number>()
  private count = 0

  asks(person: string): Ask {
    return async (path, input) => {
      const value = path === '/sealed/news' ? this.news(person, input as Json) : path === '/sealed/ask' ? this.answers(person, input as Wanted) : this.anew(person)
      return { ok: true, value: JSON.parse(JSON.stringify(value)), reason: '' }
    }
  }

  rang(person: string): void {
    this.rings.set(person, (this.rings.get(person) ?? 0) + 1)
  }

  private anew(person: string): Json {
    for (const place of this.devices.keys()) if (place.startsWith(`${person} `)) this.devices.delete(place)
    this.identities.delete(person)
    for (const note of this.notes.keys()) if (note.includes(person)) this.notes.delete(note)
    this.rang(person)
    return {}
  }

  private news(person: string, { device, rings, taken }: Json): Json {
    const place = placed(person, device)
    if (this.ended.has(place)) return { ended: true }
    const toDevice = this.waiting.get(place) ?? []
    this.waiting.delete(place)
    const changed = [...this.rings].filter(([one, ring]) => rings[one] !== ring).map(([one]) => one)
    return { toDevice, changed, left: [], counts: { signed_curve25519: this.spare.get(place)?.length ?? 0 }, unused: ['signed_curve25519'], taken, rings: Object.fromEntries(this.rings) }
  }

  private answers(person: string, { device, method, path, body }: Wanted): Json {
    const ok = (told: unknown = {}) => ({ status: 200, body: told })
    const [area, what, ...rest] = path.split('/')
    if (area === 'keys' && what === 'upload') return ok(this.uploads(person, device, body))
    if (area === 'keys' && what === 'query') return ok(this.knows(Object.keys(body.device_keys)))
    if (area === 'keys' && what === 'claim') return ok(this.gives(body.one_time_keys))
    if (area === 'keys' && what === 'device_signing') {
      if (this.identities.has(person)) return { status: 401, body: {} }
      this.identities.set(person, body)
      this.rang(person)
      return ok()
    }
    if (area === 'keys' && what === 'signatures') return ok(this.signs(body))
    if (area === 'sendToDevice') return ok(this.carries(person, what ?? '', body.messages))
    if (area === 'rooms') {
      this.count += 1
      const id = `$event${this.count}`
      this.sent.push({ id, person, room: what ?? '', content: body })
      return ok({ event_id: id })
    }
    if (method === 'GET') return this.notes.has(`${area}/${what}/${rest.join('/')}`) ? ok(this.notes.get(`${area}/${what}/${rest.join('/')}`)) : { status: 404, body: {} }
    this.notes.set(`${area}/${what}/${rest.join('/')}`, body)
    return ok({ version: '1' })
  }

  private uploads(person: string, device: string, body: Json): Json {
    const place = placed(person, device)
    if (body.device_keys) {
      this.devices.set(place, body.device_keys)
      this.rang(person)
    }
    const all = [...(this.spare.get(place) ?? []), ...Object.entries(body.one_time_keys ?? {})]
    this.spare.set(place, all)
    return { one_time_key_counts: { signed_curve25519: all.length } }
  }

  private knows(people: string[]): Json {
    const told: Json = { device_keys: {}, master_keys: {}, self_signing_keys: {}, user_signing_keys: {} }
    for (const person of people) {
      const own = [...this.devices].filter(([place]) => place.startsWith(`${person} `))
      told.device_keys[person] = Object.fromEntries(own.map(([place, keys]) => [place.slice(person.length + 1), keys]))
      for (const [kind, key] of Object.entries(this.identities.get(person) ?? {})) if (kind.endsWith('_key')) told[`${kind}s`][person] = key
    }
    return told
  }

  private gives(asked: Json): Json {
    const told: Json = {}
    for (const [person, devices] of Object.entries(asked)) {
      for (const device of Object.keys(devices)) {
        const found = this.spare.get(placed(person, device))?.shift()
        if (found) (told[person] ??= {})[device] = { [found[0]]: found[1] }
      }
    }
    return { one_time_keys: told, failures: {} }
  }

  private signs(body: Json): Json {
    for (const [person, targets] of Object.entries(body)) {
      for (const [target, signed] of Object.entries<Json>(targets)) {
        const keys = this.devices.get(placed(person, target)) ?? this.identities.get(person)?.master_key
        for (const [signer, all] of Object.entries<Json>(signed.signatures ?? {})) keys.signatures[signer] = { ...keys.signatures[signer], ...all }
      }
      this.rang(person)
    }
    return { failures: {} }
  }

  private carries(sender: string, type: string, messages: Json): Json {
    for (const [person, devices] of Object.entries(messages)) {
      for (const [device, content] of Object.entries<Json>(devices)) {
        this.carried.push({ to: person, content })
        for (const place of [...this.devices.keys()].filter((one) => one === placed(person, device) || (device === '*' && one.startsWith(`${person} `)))) this.waiting.set(place, [...(this.waiting.get(place) ?? []), { sender, type, content }])
      }
    }
    return {}
  }
}
