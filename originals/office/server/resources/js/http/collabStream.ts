import type { CheckpointStored, CollabEvent } from '@/types/api'
import { HttpFailure } from './client'
import { SseParser } from './collabSse'

function parseEvent(data: string): CollabEvent {
  const event: CollabEvent = JSON.parse(data)
  return event
}

export async function openCollabStream(url: string, signal: AbortSignal, onEvent: (event: CollabEvent) => void): Promise<void> {
  let response: Response
  try {
    response = await fetch(url, {
      signal,
      headers: { Accept: 'text/event-stream' },
      credentials: 'same-origin',
    })
  } catch (cause) {
    if (signal.aborted) return
    throw new HttpFailure(0, 'network', String(cause))
  }
  if (!response.ok || !response.body) throw new HttpFailure(response.status, 'http_error', `HTTP ${response.status}`)
  const reader = response.body.pipeThrough(new TextDecoderStream()).getReader()
  const parser = new SseParser()
  try {
    for (;;) {
      const { value, done } = await reader.read()
      if (done) return
      for (const message of parser.push(value)) {
        if (message.event === 'update' && message.data !== '</stream>') onEvent(parseEvent(message.data))
      }
    }
  } catch (cause) {
    if (signal.aborted) return
    throw new HttpFailure(0, 'network', String(cause))
  } finally {
    reader.releaseLock()
  }
}

function xsrf(): string | null {
  const match = document.cookie.split('; ').find((part) => part.startsWith('XSRF-TOKEN='))
  return match ? decodeURIComponent(match.slice('XSRF-TOKEN='.length)) : null
}

export type CheckpointPosition = { epoch: number; upToSeq: number; revision: string }

export async function storeCheckpoint(fileId: number, position: CheckpointPosition, file: Blob): Promise<CheckpointStored> {
  const headers: Record<string, string> = { Accept: 'application/json', 'Content-Type': 'application/octet-stream' }
  const token = xsrf()
  if (token) headers['X-XSRF-TOKEN'] = token
  const query = new URLSearchParams({ epoch: String(position.epoch), upToSeq: String(position.upToSeq), revision: position.revision })
  const response = await fetch(`/editing/${fileId}/checkpoint?${query}`, { method: 'PUT', headers, body: file, credentials: 'same-origin' })
  if (!response.ok) throw new HttpFailure(response.status, 'http_error', `HTTP ${response.status}`)
  return response.json()
}

export async function replayCheckpoint(fileId: number, position: CheckpointPosition): Promise<CheckpointStored> {
  const headers: Record<string, string> = { Accept: 'application/json' }
  const token = xsrf()
  if (token) headers['X-XSRF-TOKEN'] = token
  const query = new URLSearchParams({ epoch: String(position.epoch), upToSeq: String(position.upToSeq), revision: position.revision })
  const response = await fetch(`/editing/${fileId}/checkpoint/replay?${query}`, { method: 'POST', headers, credentials: 'same-origin' })
  if (!response.ok) throw new HttpFailure(response.status, 'http_error', `HTTP ${response.status}`)
  return response.json()
}

export type LockState = { held: boolean; by?: string; expiresAt: number }

export async function acquireLock(fileId: number, connection: string): Promise<LockState> {
  const headers: Record<string, string> = { Accept: 'application/json' }
  const token = xsrf()
  if (token) headers['X-XSRF-TOKEN'] = token
  const response = await fetch(`/editing/${fileId}/lock?connection=${encodeURIComponent(connection)}`, { method: 'POST', headers, credentials: 'same-origin' })
  if (!response.ok) throw new HttpFailure(response.status, 'http_error', `HTTP ${response.status}`)
  return response.json()
}

export async function releaseLock(fileId: number, connection: string): Promise<void> {
  const headers: Record<string, string> = { Accept: 'application/json' }
  const token = xsrf()
  if (token) headers['X-XSRF-TOKEN'] = token
  const response = await fetch(`/editing/${fileId}/lock?connection=${encodeURIComponent(connection)}`, { method: 'DELETE', headers, credentials: 'same-origin' })
  if (!response.ok) throw new HttpFailure(response.status, 'http_error', `HTTP ${response.status}`)
}
