import { describe, expect, test } from 'vitest'
import type { MailMessageView, MailSenderView } from '@/types/api'
import { addressList, blank, forward, fromDraft, quote, reply, type ComposeWords } from './compose'

const words: ComposeWords = {
  replyPrefix: 'Re: ',
  forwardPrefix: 'Fwd: ',
  wrote: (who, when) => `${who} wrote on ${when}:`,
  forwarded: '---------- Forwarded message ----------',
  labels: { from: 'From', date: 'Date', subject: 'Subject', to: 'To' },
}

const senders: MailSenderView[] = [{ name: 'Alice', address: 'alice@here.example' }]

const message: MailMessageView = {
  message: { mailboxId: 1, uid: 7 },
  subject: 'Plan',
  from: { name: 'Carol', address: 'carol@far.example' },
  to: [{ name: '', address: 'alice@here.example' }, { name: 'Bob', address: 'bob@here.example' }],
  cc: [{ name: '', address: 'dave@far.example' }],
  bcc: [],
  sentAt: 0,
  seen: true,
  flagged: false,
  answered: false,
  labels: [],
  draft: false,
  text: 'first\n\nsecond',
  body: null,
  attachments: [{ index: 0, name: 'a.pdf', contentType: 'application/pdf', size: 3 }],
}

describe('composing', () => {
  test('a reply goes to the sender only and keeps the thread reference', () => {
    const init = reply(message, senders, false, words, 'Mon')
    expect(init.to).toBe('Carol <carol@far.example>')
    expect(init.cc).toBe('')
    expect(init.subject).toBe('Re: Plan')
    expect(init.replyTo).toEqual(message.message)
    expect(init.from).toBe('alice@here.example')
    expect(init.body).toContain('Carol wrote on Mon:\n> first\n>\n> second')
  })

  test('reply all drops the own address and keeps the others', () => {
    const init = reply(message, senders, true, words, 'Mon')
    expect(init.to).toBe('Carol <carol@far.example>, Bob <bob@here.example>')
    expect(init.cc).toBe('dave@far.example')
  })

  test('a prefix is never doubled', () => {
    expect(reply({ ...message, subject: 'RE: Plan' }, senders, false, words, 'x').subject).toBe('RE: Plan')
    expect(forward({ ...message, subject: 'Fwd: Plan' }, senders, words, 'x').subject).toBe('Fwd: Plan')
  })

  test('a forward carries the attachments of the original', () => {
    const init = forward(message, senders, words, 'Mon')
    expect(init.kept).toHaveLength(1)
    expect(init.source).toEqual(message.message)
    expect(init.body).toContain('From: Carol <carol@far.example>')
  })

  test('a draft reopens with its recipients and replaces itself on saving', () => {
    const init = fromDraft({ ...message, from: { name: 'Alice', address: 'alice@here.example' }, bcc: [{ name: '', address: 'x@far.example' }] }, senders)
    expect(init.draft).toEqual(message.message)
    expect(init.bcc).toBe('x@far.example')
    expect(init.body).toBe('first\n\nsecond')
  })

  test('the signature sits above the quote of a reply and alone in a new message', () => {
    expect(reply(message, senders, false, words, 'Mon', 'Anna').body.startsWith('\n\n-- \nAnna\n\nCarol wrote')).toBe(true)
    expect(forward(message, senders, words, 'Mon', 'Anna').body.startsWith('\n\n-- \nAnna\n\n---')).toBe(true)
    expect(blank(senders, 'Anna').body).toBe('\n\n-- \nAnna')
    expect(blank(senders).body).toBe('')
  })

  test('addresses split on commas, semicolons and lines', () => {
    expect(addressList('a@x.example, b@x.example;\nc@x.example ')).toEqual(['a@x.example', 'b@x.example', 'c@x.example'])
    expect(quote('a\n\nb')).toBe('> a\n>\n> b')
  })
})
