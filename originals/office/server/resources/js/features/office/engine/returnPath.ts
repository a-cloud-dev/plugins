import { urls, withQuery } from '@/http/url'

export function returnPath(parentId: number | undefined, fileId: number): string {
  return withQuery(urls.folder(parentId ?? null), { select: fileId })
}
