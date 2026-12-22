import type { ChatCallJoin, ChatUpload, FileEntry, TypingChatRoom } from '@/types/api'
import { call } from './client'
import { withQuery } from './url'
import { readXsrfToken, sendBinary } from './xsrf'

export const chatApi = {
  typing: (room: string, body: TypingChatRoom) => call<null>('put', `/chat/rooms/${encodeURIComponent(room)}/typing`, body),
  join: (room: string) => call<ChatCallJoin>('post', `/chat/rooms/${encodeURIComponent(room)}/call`),
  leave: (room: string, identity: string) => {
    const token = readXsrfToken()
    return fetch(`/chat/rooms/${encodeURIComponent(room)}/call`, {
      method: 'DELETE',
      headers: {
        'x-chat-device': identity.slice(identity.lastIndexOf(':') + 1),
        ...(token ? { 'X-XSRF-TOKEN': token } : {}),
      },
      credentials: 'same-origin',
    }).then(() => undefined)
  },
  save: (media: string, folderId: number) => call<FileEntry>('post', `/chat/media/${encodeURIComponent(media)}/save`, { folderId }),
  upload: (file: File, onProgress: (percent: number) => void): Promise<ChatUpload> =>
    sendBinary<ChatUpload>(withQuery('/chat/uploads', { name: file.name, mime: file.type || 'application/octet-stream' }), file, onProgress),
}

export function openChatStream(onChange: () => void, onOpen: (open: boolean) => void = () => undefined): () => void {
  const source = new EventSource('/chat/events')
  source.addEventListener('update', () => onChange())
  source.onopen = () => onOpen(true)
  source.onerror = () => onOpen(false)
  return () => source.close()
}
