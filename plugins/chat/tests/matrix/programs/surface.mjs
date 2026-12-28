import assert from 'node:assert/strict'
import { createRequire } from 'node:module'

const { chromium } = createRequire(`${process.cwd()}/`)('playwright')
const HOME = 'http://127.0.0.1:8448'
const { CLOUD, PASSWORD } = process.env
const WORD = 'a-word-for-programs'
const SECRET = 'Moonraker-7731'
const SURFACE = 'iframe[data-slot=surface]'
const ROOM = [{ type: 'm.room.encryption', state_key: '', content: { algorithm: 'm.megolm.v1.aes-sha2' } }]
const sent = []

async function home(token, method, path, body) {
  sent.push(`${path} ${body ?? ''}`)
  const headers = token ? { authorization: `Bearer ${token}` } : {}
  const answer = await fetch(`${HOME}/_matrix/client/v3/${path}`, { method, body: body ?? undefined, headers })
  return [answer.status, await answer.text()]
}

async function passOf(user) {
  const asked = { type: 'm.login.password', identifier: { type: 'm.id.user', user }, password: WORD }
  const [, text] = await home(null, 'POST', 'login', JSON.stringify(asked))
  return JSON.parse(text)
}

async function settle({ base, pass }) {
  class Shelf {
    kept = new Map()
    async names() { return [...this.kept.keys()] }
    async read(names) { return names.map((name) => this.kept.get(name)) }
    async change(put, drop) {
      for (const name of drop) this.kept.delete(name)
      for (const [name, bytes] of put) this.kept.set(name, bytes)
    }
  }
  const since = performance.now()
  const library = await import(`${base}keys.js`)
  await library.default({ module_or_path: `${base}keys_bg.wasm` })
  const loaded = performance.now()
  const shelf = new Shelf()
  globalThis.opens = async () => { globalThis.keys = await library.Keys.open(shelf, pass.user_id, pass.device_id) }
  globalThis.asks = async (method, path, body) => {
    const [status, text] = await globalThis.home(pass.access_token, method, path, body && JSON.stringify(body))
    if (status !== 200) throw new Error(`${path} ${status} ${text}`)
    return JSON.parse(text)
  }
  await globalThis.opens()
  return { load: Math.round(loaded - since), open: Math.round(performance.now() - loaded) }
}

function learn() {
  let since = ''
  let count = 0
  const events = []
  const post = async (letters) => {
    for (const { id, kind, method, path, body } of letters) await keys.told(id, kind, JSON.stringify(await asks(method, path, body)))
    return letters.length
  }
  const rests = async () => { while (await post(JSON.parse(await keys.letters()))); }
  const looks = async () => {
    const news = await asks('GET', `sync${since && `?since=${since}`}`)
    since = news.next_batch
    await keys.hears(JSON.stringify({ toDevice: news.to_device?.events ?? [], deviceLists: news.device_lists ?? {}, counts: news.device_one_time_keys_count ?? {}, unused: news.device_unused_fallback_key_types }))
    for (const [room, { timeline }] of Object.entries(news.rooms?.join ?? {})) events.push(...timeline.events.map((event) => ({ ...event, room })))
    await rests()
  }
  const prepares = async (room, people) => { while (await post(JSON.parse(await keys.prepares(room, people)))); }
  const seals = (room, people, body) => keys.seals(room, people, 'm.room.message', JSON.stringify({ msgtype: 'm.text', body }))
  const knows = async (people) => { await keys.knows(people); await rests() }
  const signs = async () => { await rests(); await post(JSON.parse(await keys.signs())) }
  const says = async (room, people, body) => {
    await knows(people)
    await prepares(room, people)
    const content = JSON.parse(await seals(room, people, body))
    await asks('PUT', `rooms/${encodeURIComponent(room)}/send/m.room.encrypted/line-${count += 1}`, content)
  }
  const reads = async (room, words) => {
    for (let tries = 0; tries < 100; tries += 1) {
      await looks()
      for (const event of events.filter((one) => one.type === 'm.room.encrypted' && one.room === room)) {
        const opened = await keys.opens(room, JSON.stringify(event)).then(JSON.parse, () => ({}))
        if (opened.content?.body === words) return opened.trust
      }
    }
    throw new Error('waited in vain')
  }
  const times = async (room, people, most) => {
    await prepares(room, people)
    const start = performance.now()
    for (let line = 0; line < most; line += 1) await seals(room, people, `line ${line}`)
    return (performance.now() - start) / most
  }
  Object.assign(globalThis, { knows, signs, says, reads, times })
}

const browser = await chromium.launch()
const asked = []

async function enter(user, viewport, slower) {
  const context = await browser.newContext({ viewport })
  const page = await context.newPage()
  page.on('request', (one) => asked.push(`${one.url()} ${one.postData() ?? ''}`))
  await page.goto(`${CLOUD}/login`)
  await page.locator('input').first().fill('admin')
  await page.locator('input[type=password]').fill(PASSWORD)
  await page.keyboard.press('Enter')
  await page.waitForURL((url) => !url.pathname.includes('login'))
  await page.exposeFunction('home', home)
  await page.goto(`${CLOUD}/apps/chat/`)
  await page.frameLocator(SURFACE).locator('main').waitFor()
  await (await context.newCDPSession(page)).send('Emulation.setCPUThrottlingRate', { rate: slower })
  const frame = await (await page.locator(SURFACE).elementHandle()).contentFrame()
  const pass = await passOf(user)
  const base = `${frame.url().replace('plugin-surface', 'plugin-assets').replace(/\/[^/]*$/, '')}/sealed/keys/`
  console.log(user, await frame.evaluate(settle, { base, pass }))
  await frame.evaluate(learn)
  await frame.evaluate(() => signs())
  return { person: pass.user_id, does: (what, ...given) => frame.evaluate(([name, args]) => globalThis[name](...args), [what, given]) }
}

const ada = await enter('ada', { width: 1440, height: 900 }, 1)
const ben = await enter('ben', { width: 375, height: 812 }, 4)
const both = [ada.person, ben.person]
const { room_id: room } = await ada.does('asks', 'POST', 'createRoom', { name: 'Quiet pier', invite: [ben.person], initial_state: ROOM })
await ben.does('asks', 'POST', `rooms/${encodeURIComponent(room)}/join`, {})

await ada.does('says', room, both, `${SECRET} one`)
assert.equal(await ben.does('reads', room, `${SECRET} one`), 'nobody')
await ben.does('knows', both)
assert.equal(await ben.does('reads', room, `${SECRET} one`), 'vouched')
await ada.does('opens')
await ben.does('opens')
await ben.does('says', room, both, `${SECRET} two`)
assert.equal(await ada.does('reads', room, `${SECRET} two`), 'vouched')
console.log('one message sealed in', (await ada.does('times', room, both, 90)).toFixed(2), 'ms, four times slower', (await ben.does('times', room, both, 90)).toFixed(2), 'ms')

assert.deepEqual([...sent, ...asked].filter((one) => one.includes(SECRET)), [])
console.log('nothing readable in', sent.length, 'requests of the keys and', asked.length, 'of the page')
await browser.close()
