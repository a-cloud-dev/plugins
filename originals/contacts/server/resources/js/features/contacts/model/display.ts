import type { ContactSummary } from '@/types/api'
import { normalizeHref } from '@/http/href'

export const STARRED = 'starred'

export function listName(summary: Pick<ContactSummary, 'fullName' | 'organization' | 'email' | 'phone'>): string {
  return summary.fullName.trim() || summary.organization.trim() || summary.email || summary.phone || ''
}

export function companyLine(organization: string, jobTitle: string): string {
  return [jobTitle.trim(), organization.trim()].filter(Boolean).join(', ')
}

export function initialsOf(name: string): string {
  const words = name.trim().split(/[\s@.]+/).filter(Boolean)
  const first = words[0]?.[0] ?? '?'
  const second = words.length > 1 ? (words[words.length - 1]?.[0] ?? '') : ''
  return `${first}${second}`.toUpperCase()
}

export function photoUrl(book: string, uid: string, etag: string): string {
  return `/contacts/books/${encodeURIComponent(book)}/cards/${encodeURIComponent(uid)}/photo?v=${encodeURIComponent(etag)}`
}

export function telHref(phone: string): string {
  return `tel:${phone.replace(/[^+\d]/g, '')}`
}

export function websiteHref(value: string): string | undefined {
  return normalizeHref(value) ?? undefined
}

export function addressLines(address: { street: string; locality: string; region: string; postalCode: string; country: string }): string[] {
  const city = [address.postalCode, address.locality].filter((part) => part.trim()).join(' ')
  return [address.street, city, address.region, address.country].map((line) => line.trim()).filter(Boolean)
}

export function mapsHref(lines: readonly string[]): string {
  return `https://www.openstreetmap.org/search?query=${encodeURIComponent(lines.join(', '))}`
}

export const PRESET_LABELS = ['home', 'work', 'mobile', 'other'] as const
export const DATE_LABELS = ['anniversary', 'other'] as const
export const PHONE_LABELS = ['mobile', 'home', 'work', 'main', 'fax', 'other'] as const
