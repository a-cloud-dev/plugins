import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import type { Frame } from './generated.ts'
import { KEYS } from '../surface/talk/keys.ts'
import { MESSAGE_KEYS, TALK_KEYS } from './shared/keyList.ts'

const frame: Frame = { me: '1', name: 'Ada', rooms: [], status: { emoji: '', words: '', until: null, presence: '' }, more_rooms: false, shelves: [], due: 0, news: 0, teams: [], ringing: null, calendar: false, sealing: null, has_keys: false, sealed_away: false }

test('the window of the cloud behind ? knows every key of Chat', async () => {
  const page = await openPage({ view: 'Home', data: JSON.parse(JSON.stringify({ frame })) })
  const told = page.all('Hotkey').map((one) => one.props)
  expect(told.map((one) => one.keys)).toEqual(expect.arrayContaining([...TALK_KEYS, ...MESSAGE_KEYS].map(([keys]) => keys)))
  expect(told.every((one) => one.group !== undefined)).toBe(true)
})

test('every key the talk surface hears is told', () => {
  const told = TALK_KEYS.map(([keys]) => keys)
  const heard = Object.keys(KEYS).map((keys) => keys.replace('arrow', ''))
  expect(heard.filter((keys) => !told.includes(keys))).toEqual([])
})

test('the entry under the own picture and Ctrl . open the window of the cloud, Chat has none of its own', async () => {
  const page = await openPage({ view: 'Home', data: JSON.parse(JSON.stringify({ frame })) })
  expect(page.all('KeyHelp')).toEqual([])
  await page.fire(page.find('Surface'), 'message', { type: 'key', data: 'shortcuts' })
  expect(page.find('KeyHelp').props.open).toBe(true)
  expect(page.all('Dialog')).toEqual([])
})
