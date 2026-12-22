import { call } from '@/http/client'
import { withQuery } from '@/http/url'
import type { MailComposeFields, MailDraftSaved, MailFlagRequest, MailLabelRequest, MailMoveRequest, MailRuleRequest, MailRuleView, MailSavedFile, MailVacationView, MailboxView, MailSettingsView, MailSuggestion } from '@/types/api'

export const mailApi = {
  flag: (body: MailFlagRequest) => call<void>('post', '/mail/messages/flags', body),
  label: (body: MailLabelRequest) => call<void>('post', '/mail/messages/labels', body),
  move: (body: MailMoveRequest) => call<void>('post', '/mail/messages/move', body),
  createFolder: (name: string) => call<MailboxView>('post', '/mail/folders', { name }),
  renameFolder: (id: number, name: string) => call<MailboxView>('put', `/mail/folders/${id}`, { name }),
  deleteFolder: (id: number) => call<void>('delete', `/mail/folders/${id}`),
  saveSettings: (body: MailSettingsView) => call<MailSettingsView>('put', '/mail/settings', body),
  suggest: (q: string, signal?: AbortSignal) => call<MailSuggestion[]>('get', withQuery('/mail/suggestions', { q }), undefined, signal),
  saveAttachment: (mailboxId: number, uid: number, index: number) => call<MailSavedFile>('post', `/mail/messages/${mailboxId}/${uid}/attachments/${index}/save`),
  createRule: (body: MailRuleRequest) => call<MailRuleView>('post', '/mail/rules', body),
  updateRule: (id: number, body: MailRuleRequest) => call<MailRuleView>('put', `/mail/rules/${id}`, body),
  deleteRule: (id: number) => call<void>('delete', `/mail/rules/${id}`),
  saveVacation: (body: MailVacationView) => call<MailVacationView>('put', '/mail/vacation', body),
  send: (form: FormData) => call<void>('post', '/mail/send', form),
  saveDraft: (form: FormData) => call<MailDraftSaved>('post', '/mail/drafts', form),
}

export function composeForm(fields: MailComposeFields, files: File[], inline: File[] = []): FormData {
  const form = new FormData()
  form.append('fields', JSON.stringify(fields))
  files.forEach((file) => form.append('files[]', file))
  inline.forEach((file) => form.append('inline[]', file))
  return form
}
