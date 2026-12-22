import { expect, test } from 'vitest'
import { translatorFor } from '@/i18n'
import { fileEntries, personEntries, topicEntries } from './entries'

const t = translatorFor('en')
const SUITE = { calls: true, disabled: [] }
const ids = (entries: readonly { id: string }[]) => entries.map((entry) => entry.id)

test('a colleague can be reached by message, call, mail and event', () => {
  expect(ids(personEntries({ name: 'Jonas', email: 'jonas@example.org', username: 'jonas' }, t, SUITE))).toEqual(['connect-chat', 'connect-video', 'connect-audio', 'connect-mail', 'connect-event'])
})

test('an outsider without an account gets no chat or call, and can become a contact', () => {
  expect(ids(personEntries({ name: 'Ada', email: 'ada@example.org' }, t, SUITE, false))).toEqual(['connect-mail', 'connect-event', 'connect-contact'])
})

test('apps that are switched off and calls without a call server are not offered', () => {
  expect(ids(personEntries({ name: 'Jonas', email: 'jonas@example.org', username: 'jonas' }, t, { calls: false, disabled: ['mail'] }))).toEqual(['connect-chat', 'connect-event'])
  expect(ids(fileEntries({ id: 1, name: 'Plan', link: '/office/1' }, t, { calls: true, disabled: ['projects', 'chat'] }))).toEqual(['connect-mail', 'connect-event'])
})

test('a topic is never offered to the app it comes from', () => {
  expect(ids(topicEntries({ title: 'Launch' }, t, SUITE, 'mail'))).toEqual(['connect-event', 'connect-issue', 'connect-wiki', 'connect-chat'])
  expect(ids(topicEntries({ title: 'Launch' }, t, SUITE, 'wiki'))).toEqual(['connect-event', 'connect-issue', 'connect-chat', 'connect-mail'])
})

test('zone policies hide hidden apps and lock VPN-only apps', () => {
  const access = {
    zone: { id: 'public', label: 'Public', rank: 0 },
    apps: {
      projects: { state: 'locked' as const, requiredZone: 'vpn', zoneLabel: 'Corporate VPN' },
      wiki: { state: 'hidden' as const, requiredZone: 'vpn', zoneLabel: 'Corporate VPN' },
    },
    plugins: {},
  }
  const entries = topicEntries({ title: 'Launch' }, t, { ...SUITE, access }, 'mail')
  expect(ids(entries)).toEqual(['connect-event', 'connect-issue', 'connect-chat'])
  const issue = entries.find((entry) => entry.id === 'connect-issue')
  expect(issue && !('kind' in issue) ? issue.disabled : false).toBe(true)
  expect(issue && !('kind' in issue) ? issue.label : '').toContain('Corporate VPN')
})
