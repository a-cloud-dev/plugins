import assert from 'node:assert/strict'
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'

const load = createRequire(`${process.cwd()}/`)
const main = load.resolve('matrix-js-sdk')
const sdk = await import(pathToFileURL(main).href)
const { SlidingSync } = await import(new URL('sliding-sync.js', pathToFileURL(main)).href)
const HOME = 'http://127.0.0.1:8448'
const WORD = 'a-word-for-programs'
const quiet = { trace() {}, debug() {}, info() {}, warn() {}, error() {}, getChild: () => quiet }
const FACTS = [['m.room.name', ''], ['m.room.topic', ''], ['m.room.create', ''], ['m.room.encryption', ''], ['m.room.member', '$ME'], ['m.room.member', '$LAZY']]

const until = async (test, what) => {
  for (let tries = 0; tries < 400; tries += 1) {
    const found = await test()
    if (found) return found
    await new Promise((done) => setTimeout(done, 20))
  }
  throw new Error(`waited in vain for ${what}`)
}

const enter = async (user) => {
  const door = sdk.createClient({ baseUrl: HOME, logger: quiet })
  const pass = await door.loginRequest({ type: 'm.login.password', identifier: { type: 'm.id.user', user }, password: WORD })
  const client = sdk.createClient({ baseUrl: HOME, accessToken: pass.access_token, userId: pass.user_id, deviceId: pass.device_id, logger: quiet })
  await client.initRustCrypto({ useIndexedDB: false })
  const lists = new Map([['all', { ranges: [[0, 19]], timeline_limit: 1, required_state: FACTS }]])
  const short = new SlidingSync(HOME, lists, { timeline_limit: 20, required_state: [['*', '*']] }, client, 5000)
  await client.startClient({ slidingSync: short })
  await until(() => client.getSyncState() !== null, 'the first sync')
  return { client, short }
}

const texts = (client, room) => (client.getRoom(room)?.getLiveTimeline().getEvents() ?? []).map((event) => event.getContent().body).filter(Boolean)
const hears = (client, room, words) => until(() => texts(client, room).includes(words), `"${words}"`)

const { client: ada } = await enter('ada')
const { client: ben, short } = await enter('ben')
assert.ok(await ben.doesServerSupportUnstableFeature('org.matrix.simplified_msc3575'))

const { room_id: room } = await ada.createRoom({ name: 'Harbour tours', topic: 'Boats and guests', invite: [ben.getUserId()] })
await until(() => ben.getRoom(room)?.getMyMembership() === 'invite', 'the invitation')
await ben.joinRoom(room)
await until(() => ben.getRoom(room)?.getMyMembership() === 'join', 'the room')
assert.equal(ben.getRoom(room).name, 'Harbour tours')
const { event_id: first } = await ada.sendTextMessage(room, 'The boat leaves at nine')
await hears(ben, room, 'The boat leaves at nine')
await until(() => ben.getRoom(room).getUnreadNotificationCount() === 1, 'the count')
for (const text of ['One', 'Two', 'Three']) await ada.sendTextMessage(room, text)
await hears(ben, room, 'Three')

short.modifyRoomSubscriptions(new Set([room]))
await until(() => ben.getRoom(room).currentState.getStateEvents('m.room.power_levels', ''), 'the whole state')
await until(() => ['One', 'Two', 'Three'].every((text) => texts(ben, room).includes(text)), 'the messages before')
assert.equal(new Set(texts(ben, room)).size, texts(ben, room).length)

await ada.sendTyping(room, true, 4000)
await until(() => ben.getRoom(room).getMember(ada.getUserId())?.typing, 'the typing')
await ben.sendReadReceipt(ben.getRoom(room).findEventById(first))
await until(() => ada.getRoom(room).hasUserReadEvent(ben.getUserId(), first), 'the receipt')

const { room_id: secret } = await ada.createRoom({
  name: 'Quiet pier', invite: [ben.getUserId()],
  initial_state: [{ type: 'm.room.encryption', state_key: '', content: { algorithm: 'm.megolm.v1.aes-sha2' } }],
})
await until(() => ben.getRoom(secret)?.getMyMembership() === 'invite', 'the second invitation')
await ben.joinRoom(secret)
await until(() => ada.getCrypto().isEncryptionEnabledInRoom(secret), 'the encryption')
await until(async () => (await ada.getRoom(secret).getEncryptionTargetMembers()).length === 2, 'the guest')
await ada.sendTextMessage(secret, 'Under the third stone')
await hears(ben, secret, 'Under the third stone')

await ben.leave(room)
await until(() => ben.getRoom(room)?.getMyMembership() === 'leave', 'the end')
for (const client of [ada, ben]) client.stopClient()
if (process.argv.includes('--finish')) await fetch(`${HOME}/finished`).catch(() => undefined)
console.log('the short web was content')
process.exit(0)
