import type { MailAttachmentView, MailComposeFields, MailRef } from '@/types/api'
import { addressList, type ComposeInit } from './compose'

export type PickedFile = { id: number; name: string }

export type SaveState = 'idle' | 'saving' | 'saved' | 'failed'

export type Form = {
  from: string
  to: string
  cc: string
  bcc: string
  subject: string
  body: string
  files: File[]
  kept: MailAttachmentView[]
  cloud: PickedFile[]
  inline: File[]
  extra: boolean
  busy: boolean
  picking: boolean
  touched: boolean
  saved: SaveState
}

export function start(init: ComposeInit): Form {
  const { from, to, cc, bcc, subject, body, kept, cloud = [] } = init
  return { from, to, cc, bcc, subject, body, files: [], kept, cloud, inline: [], extra: Boolean(cc || bcc), busy: false, picking: false, touched: false, saved: 'idle' }
}

export function merge(form: Form, change: Partial<Form>): Form {
  return { ...form, ...change }
}

export function fieldsOf(form: Form, init: ComposeInit, draft: MailRef | null): MailComposeFields {
  return {
    from: form.from,
    to: addressList(form.to),
    cc: addressList(form.cc),
    bcc: addressList(form.bcc),
    subject: form.subject,
    body: form.body,
    replyTo: init.replyTo,
    source: init.source,
    keep: form.kept.map((item) => item.index),
    fileIds: form.cloud.map((file) => file.id),
    draft,
  }
}
