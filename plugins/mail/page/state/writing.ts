import type { Doc } from '@a-cloud/ui'
import { isAddress, once, same } from '../shared/people.ts'
import type { Contact, Conversation, Draft, Frame, Kept, Message, Quote, SignatureRow, TemplateRow } from '../shared/types.ts'

type Node = { type: string; text?: string; content?: Node[]; marks?: { type: string; attrs: { href: string } }[] }
type Whole = { type: 'doc'; content: Node[] }

export type Writing = {
  draft: string
  line: string
  from: string
  to: Contact[]
  cc: Contact[]
  bcc: Contact[]
  subject: string
  body: Doc
  quote: Quote
  kept: Kept[]
  signature: number
  copies: boolean
  blind: boolean
  renamed: boolean
  below: { talk: string; message: string; draft: string }
  title: 'new' | 'reply' | 'forward' | 'draft'
}

const NO_QUOTE: Quote = { message: '', forward: false, answers: '' }
export const NOWHERE = { talk: '', message: '', draft: '' }
const nodes = (doc: Doc | null): Node[] => ((doc as unknown as Whole | null)?.content ?? [])
const whole = (content: Node[]): Doc => ({ type: 'doc', content: content.length > 0 ? content : [{ type: 'paragraph' }] }) as unknown as Doc
const blank: Node = { type: 'paragraph' }

export const plain = (doc: Doc | null): string => {
  const text = (node: Node): string => (node.text ?? '') + (node.content ?? []).map(text).join(' ')
  return nodes(doc).map(text).join('\n').trim()
}

export function signed(body: Doc | null, before: SignatureRow | undefined, after: SignatureRow | undefined): Doc {
  let held = nodes(body)
  const tail = nodes(before?.body ?? null)
  if (tail.length > 0 && JSON.stringify(held.slice(-tail.length)) === JSON.stringify(tail)) held = held.slice(0, -tail.length)
  if (!after) return whole(held)
  while (held.length > 0 && plain(whole(held.slice(-1))) === '' && held.length > 1) held = held.slice(0, -1)
  return whole([...(held.length > 0 ? held : [blank]), ...(plain(whole(held)) === '' ? [] : [blank]), ...nodes(after.body)])
}

export function templated(body: Doc | null, template: TemplateRow, signature: SignatureRow | undefined): Doc {
  const without = signed(body, signature, undefined)
  const start = plain(without) === '' ? [] : nodes(without)
  return signed(whole([...start, ...nodes(template.body)]), undefined, signature)
}

export function linked(body: Doc | null, file: { name: string; way: string }, signature: SignatureRow | undefined): Doc {
  const link = { type: 'paragraph', content: [{ type: 'text', text: file.name, marks: [{ type: 'link', attrs: { href: file.way } }] }] }
  const held = nodes(signed(body, signature, undefined))
  const last = held.at(-1)
  const kept = last && plain(whole([last])) === '' ? held.slice(0, -1) : held
  return signed(whole([...kept, link, blank]), undefined, signature)
}

const mainOf = (frame: Frame): string => (frame.identities.find((one) => one.default) ?? frame.identities[0])?.address ?? ''

function start(frame: Frame, title: Writing['title']): Writing {
  const signature = frame.signatures.find((one) => (title === 'new' ? one.for_new : one.for_replies))
  return { draft: '', line: '', from: mainOf(frame), to: [], cc: [], bcc: [], subject: '', body: signed(null, undefined, signature), quote: NO_QUOTE, kept: [], signature: signature?.id ?? 0, copies: false, blind: false, renamed: false, below: NOWHERE, title }
}

export const fresh = (frame: Frame, to = ''): Writing => ({ ...start(frame, 'new'), to: to === '' ? [] : [{ name: '', address: to }] })

const LONGEST = 500
const began = (subject: string, starts: RegExp, start: string): string => (starts.test(subject) ? subject : `${start}: ${subject}`).slice(0, LONGEST)

const ours = (frame: Frame, address: string): string => frame.identities.find((one) => same(one, { name: '', address }))?.address ?? mainOf(frame)

function reached(frame: Frame, message: Message): string {
  const everyone = [...message.to, ...message.cc]
  return frame.identities.find((one) => everyone.some((other) => same(one, other)))?.address ?? mainOf(frame)
}

export function answered(frame: Frame, open: Conversation, message: Message, all: boolean): Writing {
  const own: Contact[] = frame.identities
  const replyTo = message.body?.reply_to ?? []
  const to = message.mine ? message.to : replyTo.length > 0 ? replyTo : [message.from]
  const cc = all ? once([...(message.mine ? message.cc : [...message.to, ...message.cc])], [...own, ...to]) : []
  return {
    ...start(frame, 'reply'),
    from: message.mine ? ours(frame, message.from.address) : reached(frame, message),
    to: once(to),
    cc,
    copies: cc.length > 0,
    subject: began(open.subject, /^(re|aw|antw):/i, 'Re'),
    below: { talk: open.id, message: message.id, draft: '' },
    quote: { message: message.id, forward: false, answers: message.id },
  }
}

export function forwarded(frame: Frame, open: Conversation, message: Message): Writing {
  const kept = (message.body?.files ?? []).map(({ index, name, size }) => ({ message: message.id, index, name, size }))
  return {
    ...start(frame, 'forward'),
    from: reached(frame, message),
    subject: began(open.subject, /^(fwd?|wg):/i, 'Fwd'),
    below: { talk: open.id, message: message.id, draft: '' },
    quote: { message: message.id, forward: true, answers: '' },
    kept,
  }
}

export function resumed(frame: Frame, draft: Draft): Writing {
  const tail = (one: SignatureRow) => JSON.stringify(nodes(draft.body).slice(-nodes(one.body).length)) === JSON.stringify(nodes(one.body))
  return {
    draft: draft.draft,
    line: draft.line,
    from: ours(frame, draft.from),
    to: draft.to,
    cc: draft.cc,
    bcc: draft.bcc,
    subject: draft.subject.slice(0, LONGEST),
    body: draft.body,
    quote: draft.quote,
    kept: draft.files,
    signature: frame.signatures.find(tail)?.id ?? 0,
    copies: draft.cc.length > 0,
    blind: draft.bcc.length > 0,
    renamed: true,
    below: { talk: draft.talk, message: draft.quote.message, draft: draft.draft },
    title: 'draft',
  }
}

export function missing(writing: Writing): 'to' | 'subject' | 'text' {
  if (writing.title === 'reply') return 'text'
  if (writing.to.length === 0) return 'to'
  return hasSubject(writing) && writing.subject === '' ? 'subject' : 'text'
}

export const hasSubject = (writing: Writing) => writing.renamed || writing.title === 'new' || writing.title === 'draft'

const PROMISES = /\b(attach(ed|ment|ments)?|anbei|angehängt|anhang|beigefügt)\b/i

export const forgotFile = (writing: Writing, files: number): boolean => files === 0 && PROMISES.test(`${writing.subject} ${plain(writing.body)}`)

export function isBlank(writing: Writing, signature: SignatureRow | undefined, files: number): boolean {
  const own = plain(signed(writing.body, signature, undefined))
  return own === '' && files === 0 && writing.subject.trim() === '' && ![...writing.to, ...writing.cc, ...writing.bcc].some((one) => isAddress(one.address))
}
