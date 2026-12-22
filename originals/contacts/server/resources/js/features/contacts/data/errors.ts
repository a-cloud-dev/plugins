import { HttpFailure } from '@/http/client'

export function isStale(cause: unknown): boolean {
  return cause instanceof HttpFailure && cause.status === 409
}

export function isForbidden(cause: unknown): boolean {
  return cause instanceof HttpFailure && (cause.status === 403 || cause.status === 404)
}
