import { router } from '@inertiajs/react'
import type { FormDataConvertible } from '@inertiajs/core'
import { call } from '@/http/client'
import type { WikiAttachment, WikiPageHit, WikiDraftRequest, WikiNode, WikiPublishRequest, WikiPublished, WikiRestriction, WikiSaved, WikiTemplate, WikiVersionContent } from '@/types/api'

export const wikiApi = {
  children: (spaceId: number, parent: number | null) => call<WikiNode[]>('get', parent === null ? `/wiki/spaces/${spaceId}/tree` : `/wiki/spaces/${spaceId}/tree?parent=${parent}`),
  templates: (spaceId: number, lang: string) => call<WikiTemplate[]>('get', `/wiki/spaces/${spaceId}/templates?lang=${lang}`),
  saveDraft: (id: number, body: WikiDraftRequest) => call<WikiSaved>('put', `/wiki/pages/${id}/draft`, { ...body, model: JSON.stringify(body.model) }),
  publish: (id: number, body: WikiPublishRequest) => call<WikiPublished>('post', `/wiki/pages/${id}/publish`, { ...body, model: JSON.stringify(body.model) }),
  version: (id: number, number: number) => call<WikiVersionContent>('get', `/wiki/pages/${id}/versions/${number}`),
  find: (query: string) => call<WikiPageHit[]>('get', `/wiki/find?q=${encodeURIComponent(query)}`),
  attachments: (id: number) => call<WikiAttachment[]>('get', `/wiki/pages/${id}/attachments`),
  restrictions: (id: number) => call<WikiRestriction[]>('get', `/wiki/pages/${id}/restrictions`),
}

type Verb = 'post' | 'put' | 'delete'

type Payload = Record<string, FormDataConvertible>

type Options = { onSuccess?: () => void; onFinish?: () => void; reload?: string[] }

export function send(verb: Verb, url: string, data: Payload = {}, options: Options = {}): void {
  router.visit(url, { method: verb, data, preserveScroll: true, preserveState: true, only: options.reload, onSuccess: options.onSuccess, onFinish: options.onFinish })
}

export function visit(url: string): void {
  router.visit(url)
}

export function navigate(verb: Verb, url: string, data: Payload, handlers: { onError?: (errors: Record<string, string>) => void; onSuccess?: () => void; onFinish?: () => void } = {}): void {
  router.visit(url, { method: verb, data, onError: handlers.onError, onSuccess: handlers.onSuccess, onFinish: handlers.onFinish })
}
