import type { MailAttachmentView, MailMessageView, MailPerson, MailRef, MailSenderView } from '@/types/api'

export type ComposeInit = {
  id: number
  from: string
  to: string
  cc: string
  bcc: string
  subject: string
  body: string
  replyTo: MailRef | null
  source: MailRef | null
  kept: MailAttachmentView[]
  cloud?: { id: number; name: string }[]
  draft: MailRef | null
}

export type ComposeWords = {
  replyPrefix: string
  forwardPrefix: string
  wrote: (who: string, when: string) => string
  forwarded: string
  labels: { from: string; date: string; subject: string; to: string }
}

let counter = 0

export function personText(person: MailPerson): string {
  return person.name ? `${person.name} <${person.address}>` : person.address
}

export function displayName(person: MailPerson): string {
  return person.name || person.address
}

export function addressList(text: string): string[] {
  return text
    .split(/[,;\n]/)
    .map((part) => part.trim())
    .filter(Boolean)
}

function stripPrefix(subject: string, prefix: string): string {
  const bare = prefix.trim().toLowerCase()
  return subject.trim().toLowerCase().startsWith(bare) ? subject.trim() : `${prefix}${subject.trim()}`
}

export function quote(text: string): string {
  return text
    .split('\n')
    .map((line) => (line ? `> ${line}` : '>'))
    .join('\n')
}

export function signed(signature: string): string {
  return signature ? `\n\n-- \n${signature}` : ''
}

export function blank(senders: MailSenderView[], signature = ''): ComposeInit {
  counter += 1
  return { id: counter, from: senders[0]?.address ?? '', to: '', cc: '', bcc: '', subject: '', body: signed(signature), replyTo: null, source: null, kept: [], draft: null }
}

function others(people: MailPerson[], mine: string[]): MailPerson[] {
  return people.filter((person) => !mine.includes(person.address.toLowerCase()))
}

export function reply(message: MailMessageView, senders: MailSenderView[], all: boolean, words: ComposeWords, when: string, signature = ''): ComposeInit {
  const mine = senders.map((sender) => sender.address.toLowerCase())
  const toMe = message.from.address.toLowerCase()
  const first = mine.includes(toMe) ? message.to : [message.from]
  const recipients = all ? [...first, ...others(message.to, mine)] : first
  const unique = recipients.filter((person, at) => recipients.findIndex((other) => other.address === person.address) === at)
  const carbon = all ? others(message.cc, mine) : []
  const addressed = senders.find((sender) => [...message.to, ...message.cc].some((person) => person.address.toLowerCase() === sender.address.toLowerCase()))
  return {
    ...blank(senders),
    from: addressed?.address ?? senders[0]?.address ?? '',
    to: unique.map(personText).join(', '),
    cc: carbon.map(personText).join(', '),
    subject: stripPrefix(message.subject, words.replyPrefix),
    body: `${signed(signature)}\n\n${words.wrote(displayName(message.from), when)}\n${quote(message.text)}`,
    replyTo: message.message,
  }
}

export function forward(message: MailMessageView, senders: MailSenderView[], words: ComposeWords, when: string, signature = ''): ComposeInit {
  const { labels } = words
  const header = [
    words.forwarded,
    `${labels.from}: ${personText(message.from)}`,
    `${labels.date}: ${when}`,
    `${labels.subject}: ${message.subject}`,
    `${labels.to}: ${message.to.map(personText).join(', ')}`,
  ].join('\n')
  return {
    ...blank(senders),
    subject: stripPrefix(message.subject, words.forwardPrefix),
    body: `${signed(signature)}\n\n${header}\n\n${message.text}`,
    source: message.message,
    kept: message.attachments,
  }
}

export function fromDraft(message: MailMessageView, senders: MailSenderView[]): ComposeInit {
  return {
    ...blank(senders),
    from: senders.find((sender) => sender.address.toLowerCase() === message.from.address.toLowerCase())?.address ?? senders[0]?.address ?? '',
    to: message.to.map(personText).join(', '),
    cc: message.cc.map(personText).join(', '),
    bcc: message.bcc.map(personText).join(', '),
    subject: message.subject,
    body: message.text,
    source: message.message,
    kept: message.attachments,
    draft: message.message,
  }
}
