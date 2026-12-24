import assert from 'node:assert/strict'
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'

const load = createRequire(`${process.cwd()}/`)
const sdk = await import(pathToFileURL(load.resolve('matrix-js-sdk')).href)
const HOME = 'http://127.0.0.1:8448'
const WORD = 'a-word-for-programs'
const quiet = { trace() {}, debug() {}, info() {}, warn() {}, error() {}, getChild: () => quiet }

const signIn = async (user) => {
  const door = sdk.createClient({ baseUrl: HOME, logger: quiet })
  const pass = await door.loginRequest({ type: 'm.login.password', identifier: { type: 'm.id.user', user }, password: WORD, initial_device_display_name: `web of ${user}` })
  return sdk.createClient({ baseUrl: HOME, accessToken: pass.access_token, userId: pass.user_id, deviceId: pass.device_id, logger: quiet, timelineSupport: true })
}

const start = async (client) => {
  await client.startClient({ initialSyncLimit: 10, lazyLoadMembers: true, threadSupport: true })
  await until(() => client.isInitialSyncComplete(), 'the first sync')
}

const until = async (test, what) => {
  for (let tries = 0; tries < 400; tries += 1) {
    const found = test()
    if (found) return found
    await new Promise((done) => setTimeout(done, 20))
  }
  throw new Error(`waited in vain for ${what}`)
}

const texts = (client, room) => (client.getRoom(room)?.getLiveTimeline().getEvents() ?? []).filter((event) => event.getType() === 'm.room.message').map((event) => event.getContent().body)

const ada = await signIn('ada')
const ben = await signIn('ben')
assert.equal((await ada.whoami()).user_id, '@1:cloud.test')
await start(ada)

const { room_id: room } = await ada.createRoom({ name: 'Harbour tours', topic: 'Boats and guests', invite: [ben.getUserId()] })
await start(ben)
await until(() => ben.getRoom(room)?.getMyMembership() === 'invite', 'the invitation')
assert.equal(ben.getRoom(room).name, 'Harbour tours')
await ben.joinRoom(room)
await until(() => ben.getRoom(room)?.getMyMembership() === 'join', 'the room')

const { event_id: first } = await ada.sendTextMessage(room, 'The boat leaves at nine')
await until(() => texts(ben, room).includes('The boat leaves at nine'), 'the message')
await until(() => ben.getRoom(room).getUnreadNotificationCount() === 1, 'the count')
await ben.sendEvent(room, 'm.reaction', { 'm.relates_to': { rel_type: 'm.annotation', event_id: first, key: '👍' } })
await ada.sendEvent(room, 'm.room.message', { msgtype: 'm.text', body: '* At ten', 'm.new_content': { msgtype: 'm.text', body: 'At ten' }, 'm.relates_to': { rel_type: 'm.replace', event_id: first } })
await until(() => texts(ben, room).includes('At ten'), 'the change')
await ben.sendMessage(room, first, { msgtype: 'm.text', body: 'I bring the guests' })
await until(() => ada.getRoom(room).getThread(first)?.length === 1, 'the thread')
const answers = await ada.relations(room, first, 'm.thread', 'm.room.message')
assert.equal(answers.events.length, 1)
assert.ok(answers.originalEvent)

const seen = ben.getRoom(room).findEventById(first)
await ben.sendReadReceipt(seen)
await until(() => ada.getRoom(room).hasUserReadEvent(ben.getUserId(), first), 'the read mark')
await until(() => ben.getRoom(room).getUnreadNotificationCount() === 0, 'nothing unread')
await ben.sendTyping(room, true, 4000)
await until(() => ada.getRoom(room).getMember(ben.getUserId())?.typing, 'typing')
await ben.sendTyping(room, false, 0)

const kept = await ada.uploadContent('08:00 Pier 3', { name: 'plan.txt', type: 'text/plain' })
await ada.sendMessage(room, { msgtype: 'm.file', body: 'plan.txt', filename: 'plan.txt', url: kept.content_uri })
await until(() => texts(ben, room).includes('plan.txt'), 'the file')

await ada.setRoomName(room, 'Harbour tours 2027')
await until(() => ben.getRoom(room).name === 'Harbour tours 2027', 'the name')
await ada.setPowerLevel(room, ben.getUserId(), 50)
await until(() => ben.getRoom(room).getMember(ben.getUserId()).powerLevel === 50, 'the role')
await ada.redactEvent(room, first)
await until(() => ben.getRoom(room).findEventById(first)?.isRedacted(), 'the deletion')

await ben.setRoomTag(room, 'm.favourite', { order: 0.5 })
await until(() => ben.getRoom(room).tags['m.favourite'], 'the tag')
await ben.addPushRule('global', 'room', room, { actions: [] })
await until(() => ben.getRoomPushRule('global', room), 'the rule')
const { room_id: talk } = await ben.createRoom({ is_direct: true, invite: [ada.getUserId()] })
await until(() => ada.getRoom(talk)?.getMyMembership() === 'invite', 'the talk')
await until(() => ben.getAccountData('m.direct')?.getContent()[ada.getUserId()]?.includes(talk), 'the list of talks')
const found = await ada.searchUserDirectory({ term: 'cleo' })
assert.equal(found.results[0].display_name, 'Cleo Marsh')

await ben.leave(room)
await until(() => ben.getRoom(room)?.getMyMembership() === 'leave', 'leaving')
await assert.rejects(ben.sendTextMessage(room, 'Hello?'))
ben.stopClient()
ada.stopClient()
await ben.logout()
await assert.rejects(ben.whoami())
if (process.argv.includes('--finish')) await fetch(`${HOME}/finished`).catch(() => undefined)
console.log('the web was content')
process.exit(0)
