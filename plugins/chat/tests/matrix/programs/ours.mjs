import assert from 'node:assert/strict'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const load = createRequire(`${process.cwd()}/`)
const sdk = await import(pathToFileURL(load.resolve('matrix-js-sdk')).href)
const { Keys } = load(resolve(process.env.SEALED))
const HOME = 'http://127.0.0.1:8448'
const WORD = 'a-word-for-programs'
const quiet = { trace() {}, debug() {}, info() {}, warn() {}, error() {}, getChild: () => quiet }
const sent = []

const until = async (test, what, most = 400) => {
  for (let tries = 0; tries < most; tries += 1) {
    const found = await test()
    if (found) return found
    await new Promise((done) => setTimeout(done, 25))
  }
  throw new Error(`waited in vain for ${what}`)
}

const door = (user) => sdk.createClient({ baseUrl: HOME, logger: quiet }).loginRequest({ type: 'm.login.password', identifier: { type: 'm.id.user', user }, password: WORD })

class Shelf {
  kept = new Map()
  async names() { return [...this.kept.keys()] }
  async read(names) { return names.map((name) => this.kept.get(name)) }
  async change(put, drop) {
    for (const name of drop) this.kept.delete(name)
    for (const [name, bytes] of put) this.kept.set(name, bytes)
  }
}

class Ours {
  since = ''
  events = []
  shelf = new Shelf()

  static async enter(user) {
    const own = new Ours()
    const pass = await door(user)
    Object.assign(own, { token: pass.access_token, person: pass.user_id, device: pass.device_id })
    await own.opens()
    return own
  }

  async opens() { this.keys = await Keys.open(this.shelf, this.person, this.device) }

  async asks(method, path, body) {
    const text = body === undefined ? undefined : JSON.stringify(body)
    sent.push(`${path} ${text}`)
    const answer = await fetch(`${HOME}/_matrix/client/v3/${path}`, { method, body: text, headers: { authorization: `Bearer ${this.token}` } })
    const told = await answer.json()
    assert.equal(answer.status, 200, `${method} ${path}: ${JSON.stringify(told)}`)
    return told
  }

  async post(letters) {
    for (const { id, kind, method, path, body } of letters) {
      const told = await this.asks(method, path, body)
      await this.keys.told(id, kind, JSON.stringify(told))
    }
    return letters.length
  }

  async rests() { while (await this.post(JSON.parse(await this.keys.letters()))); }

  async looks() {
    const news = await this.asks('GET', `sync${this.since && `?since=${this.since}`}`)
    this.since = news.next_batch
    await this.keys.hears(JSON.stringify({ toDevice: news.to_device?.events ?? [], deviceLists: news.device_lists ?? {}, counts: news.device_one_time_keys_count ?? {}, unused: news.device_unused_fallback_key_types }))
    for (const [room, { timeline }] of Object.entries(news.rooms?.join ?? {})) this.events.push(...timeline.events.map((event) => ({ ...event, room })))
    await this.rests()
  }

  async says(room, people, body) {
    await this.keys.knows(people)
    await this.rests()
    while (await this.post(JSON.parse(await this.keys.prepares(room, people))));
    const content = await this.keys.seals(room, people, 'm.room.message', JSON.stringify({ msgtype: 'm.text', body }))
    return this.asks('PUT', `rooms/${encodeURIComponent(room)}/send/m.room.encrypted/${sent.length}`, JSON.parse(content))
  }

  async reads(room, words) {
    return until(async () => {
      await this.looks()
      for (const event of this.events.filter((one) => one.type === 'm.room.encrypted' && one.room === room)) {
        const opened = await this.keys.opens(room, JSON.stringify(event)).then(JSON.parse, (error) => error.message)
        if (opened.content?.body === words) return opened
      }
    }, `"${words}"`)
  }
}

const enter = async (user) => {
  const pass = await door(user)
  const client = sdk.createClient({ baseUrl: HOME, accessToken: pass.access_token, userId: pass.user_id, deviceId: pass.device_id, logger: quiet })
  await client.initRustCrypto({ useIndexedDB: false })
  await client.startClient({ initialSyncLimit: 20 })
  await until(() => client.isInitialSyncComplete(), 'the first sync')
  return client
}

const heard = (client, room, words) => until(() => client.getRoom(room)?.getLiveTimeline().getEvents().find((event) => event.getContent().body === words && !event.isDecryptionFailure()), `"${words}"`)

const ada = await Ours.enter('ada')
await ada.rests()
await ada.post(JSON.parse(await ada.keys.signs()))
const ben = await enter('ben')
await ben.getCrypto().bootstrapCrossSigning({ authUploadDeviceSigningKeys: (send) => send(null) })
const both = [ada.person, ben.getUserId()]

const { room_id: room } = await ada.asks('POST', 'createRoom', { name: 'Quiet pier', invite: [ben.getUserId()], initial_state: [{ type: 'm.room.encryption', state_key: '', content: { algorithm: 'm.megolm.v1.aes-sha2' } }] })
await until(() => ben.getRoom(room)?.getMyMembership() === 'invite', 'the invitation')
await ben.joinRoom(room)
await until(() => ben.getCrypto().isEncryptionEnabledInRoom(room), 'the encryption')

await ada.says(room, both, 'The key lies under the third stone')
await heard(ben, room, 'The key lies under the third stone')
await ada.opens()
await ben.sendTextMessage(room, 'I found it')
assert.equal((await ada.reads(room, 'I found it')).trust, 'vouched')
await ada.says(room, both, 'Then come home')
await heard(ben, room, 'Then come home')

const made = JSON.parse(await ada.keys.makesRecovery())
for (const [kind, note] of Object.entries(made.notes)) await ada.asks('PUT', `user/${encodeURIComponent(ada.person)}/account_data/${encodeURIComponent(kind)}`, note)
const { version } = await ada.asks('POST', 'room_keys/version', made.backup)
await ada.keys.beginsBackup(version)
for (;;) {
  const letter = JSON.parse(await ada.keys.backsUp())
  if (!letter) break
  await ada.post([letter])
}

const later = await Ours.enter('ada')
await later.keys.knows(both)
await later.rests()
const notes = {}
for (const kind of Object.keys(made.notes)) notes[kind] = await later.asks('GET', `user/${encodeURIComponent(ada.person)}/account_data/${encodeURIComponent(kind)}`)
await assert.rejects(later.keys.comesBack('EsTc 1234', JSON.stringify(notes)), { message: 'wrongKey' })
await later.post(JSON.parse(await later.keys.comesBack(made.key, JSON.stringify(notes))))
const about = await later.asks('GET', 'room_keys/version')
const kept = await later.asks('GET', `room_keys/keys?version=${about.version}`)
assert.equal(await later.keys.takesBack(about.version, JSON.stringify(about), JSON.stringify(kept)), 2)
assert.equal((await later.reads(room, 'The key lies under the third stone')).trust, 'restored')
await until(() => ben.getCrypto().getUserDeviceInfo([ada.person], true).then((all) => all.get(ada.person)?.size === 2), 'the second device')
await ben.sendTextMessage(room, 'Two of you now')
assert.equal((await later.reads(room, 'Two of you now')).trust, 'vouched')
assert.equal((await ada.reads(room, 'Two of you now')).trust, 'vouched')

const all = sent.join('\n')
for (const secret of ['third stone', 'come home', made.key, made.key.replaceAll(' ', '')]) assert.ok(!all.includes(secret), secret)
ben.stopClient()
if (process.argv.includes('--finish')) await fetch(`${HOME}/finished`).catch(() => undefined)
console.log('our keys and a foreign program understood each other')
process.exit(0)
