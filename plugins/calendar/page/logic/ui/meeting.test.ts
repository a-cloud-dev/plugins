import { expect, test } from 'vitest'
import { meetingOf } from './meeting'

const empty = { location: '', links: {}, description: '', richDescription: null }

test('a meeting is found in the place, the links and the text', () => {
  const address = 'https://meet.example.test/abc-def'
  expect(meetingOf({ ...empty, location: `Room 4 or ${address}` })).toBe(address)
  expect(meetingOf({ ...empty, links: { a: { href: address, kind: 'other', title: '' } } })).toBe(address)
  expect(meetingOf({ ...empty, description: `Agenda: https://example.test/plan\n${address}.` })).toBe(address)
  expect(meetingOf({ ...empty, description: 'Join', richDescription: '<a href="https://example.zoom.us/j/1?a=1&amp;pwd=2">Join</a>' })).toBe('https://example.zoom.us/j/1?a=1&pwd=2')
})

test('the place goes before the text', () => {
  expect(meetingOf({ ...empty, location: 'https://call.example.test/a', description: 'https://call.example.test/b' })).toBe('https://call.example.test/a')
})

test('other addresses are no meeting', () => {
  const others = ['https://example.test/map', 'https://meetings.example.test/list', 'https://meet.example.test/', 'http://meet.example.test/a', 'https://notzoom.us/j/1', 'Meeting room 2']
  expect(others.filter((location) => meetingOf({ ...empty, location }) !== null)).toEqual([])
})
