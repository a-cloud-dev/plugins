import assert from 'node:assert/strict'
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'

const load = createRequire(`${process.cwd()}/`)
const sdk = await import(pathToFileURL(load.resolve('matrix-js-sdk')).href)
const HOME = 'http://127.0.0.1:8448'
const WORD = 'a-word-for-programs'
const quiet = { trace() {}, debug() {}, info() {}, warn() {}, error() {}, getChild: () => quiet }
const own = new Map()

const until = async (test, what, most = 400) => {
  for (let tries = 0; tries < most; tries += 1) {
    const found = await test()
    if (found) return found
    await new Promise((done) => setTimeout(done, 20))
  }
  throw new Error(`waited in vain for ${what}`)
}

const enter = async (user) => {
  const door = sdk.createClient({ baseUrl: HOME, logger: quiet })
  const pass = await door.loginRequest({ type: 'm.login.password', identifier: { type: 'm.id.user', user }, password: WORD })
  const client = sdk.createClient({
    baseUrl: HOME, accessToken: pass.access_token, userId: pass.user_id, deviceId: pass.device_id, logger: quiet,
    cryptoCallbacks: { getSecretStorageKey: async ({ keys }) => [Object.keys(keys)[0], own.get(user)] },
  })
  await client.initRustCrypto({ useIndexedDB: false })
  await client.startClient({ initialSyncLimit: 20 })
  await until(() => client.isInitialSyncComplete(), 'the first sync')
  return client
}

const asks = (client, path, more = {}) => fetch(`${HOME}/_matrix/client/v3/${path}`, { ...more, headers: { authorization: `Bearer ${client.getAccessToken()}` } })
const events = (client, room) => client.getRoom(room)?.getLiveTimeline().getEvents() ?? []
const reads = (client, room, words) => until(() => events(client, room).find((event) => event.getContent().body === words && !event.isDecryptionFailure()), `"${words}"`)

const ada = await enter('ada')
const ben = await enter('ben')

const secret = await ada.getCrypto().createRecoveryKeyFromPassphrase()
own.set('ada', secret.privateKey)
await ada.getCrypto().bootstrapCrossSigning({ authUploadDeviceSigningKeys: (send) => send(null) })
await ada.getCrypto().bootstrapSecretStorage({ createSecretStorageKey: async () => secret, setupNewSecretStorage: true, setupNewKeyBackup: true })
await until(() => ada.getCrypto().isCrossSigningReady(), 'the signatures')
await until(async () => (await ada.getCrypto().getActiveSessionBackupVersion()) !== null, 'the backup')

const { room_id: room } = await ada.createRoom({
  name: 'Quiet pier', invite: [ben.getUserId()],
  initial_state: [{ type: 'm.room.encryption', state_key: '', content: { algorithm: 'm.megolm.v1.aes-sha2' } }],
})
await until(() => ben.getRoom(room)?.getMyMembership() === 'invite', 'the invitation')
await ben.joinRoom(room)
await until(() => ben.getRoom(room)?.getMyMembership() === 'join', 'the room')
await until(() => ada.getRoom(room)?.getMember(ben.getUserId())?.membership === 'join', 'the guest')
await until(() => ada.getCrypto().isEncryptionEnabledInRoom(room), 'the encryption')
await until(() => ben.getCrypto().isEncryptionEnabledInRoom(room), 'the encryption')

const { event_id: first } = await ada.sendTextMessage(room, 'The key lies under the third stone')
const heard = await reads(ben, room, 'The key lies under the third stone')
assert.ok(heard.isEncrypted())
const bare = await ben.fetchRoomEvent(room, first)
assert.equal(bare.type, 'm.room.encrypted')
assert.ok(!JSON.stringify(bare).includes('third stone'))

const { event_id: second } = await ben.sendTextMessage(room, 'I found it')
await reads(ada, room, 'I found it')
await ada.sendEvent(room, 'm.reaction', { 'm.relates_to': { rel_type: 'm.annotation', event_id: second, key: '👍' } })
await until(() => events(ben, room).some((event) => event.getType() === 'm.reaction'), 'the reaction')
const plain = await asks(ada, `rooms/${encodeURIComponent(room)}/send/m.room.message/bare`, { method: 'PUT', body: '{"msgtype":"m.text","body":"plain"}' })
assert.equal(plain.status, 409)

const kept = await ada.uploadContent(new Uint8Array([1, 2, 3]), { type: 'application/octet-stream', includeFilename: false })
await ada.sendMessage(room, { msgtype: 'm.file', body: 'plan', file: { url: kept.content_uri } })
await reads(ben, room, 'plan')
const loaded = await fetch(ben.mxcUrlToHttp(kept.content_uri, undefined, undefined, undefined, false, true, true), { headers: { authorization: `Bearer ${ben.getAccessToken()}` } })
assert.deepEqual([...new Uint8Array(await loaded.arrayBuffer())], [1, 2, 3])

await until(async () => (await asks(ada, 'room_keys/version').then((answer) => answer.json())).count > 0, 'a key in the backup', 800)
const later = await enter('ada')
await until(() => later.getCrypto().userHasCrossSigningKeys(ada.getUserId(), true), 'the own signatures')
await later.getCrypto().bootstrapCrossSigning({})
await until(() => ben.getCrypto().getUserDeviceInfo([ada.getUserId()], true).then((all) => all.get(ada.getUserId())?.size === 2), 'the second device')
await later.getCrypto().loadSessionBackupPrivateKeyFromSecretStorage()
await later.getCrypto().checkKeyBackupAndEnable()
const restored = await later.getCrypto().restoreKeyBackup()
assert.ok(restored.imported > 0)
await reads(later, room, 'The key lies under the third stone')
await ben.sendTextMessage(room, 'Two of you now')
await reads(later, room, 'Two of you now')
const trust = await until(async () => {
  const found = await ada.getCrypto().getDeviceVerificationStatus(ada.getUserId(), later.getDeviceId())
  return found?.crossSigningVerified && found
}, 'the trust in the second device')
assert.ok(trust.crossSigningVerified)

await ada.redactEvent(room, first)
await until(() => events(ben, room).find((event) => event.getId() === first)?.isRedacted(), 'the deletion')
for (const client of [ada, ben, later]) client.stopClient()
if (process.argv.includes('--finish')) await fetch(`${HOME}/finished`).catch(() => undefined)
console.log('the sealed web was content')
process.exit(0)
