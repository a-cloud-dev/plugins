import type { CallToken, CreateMeetingRequest, RoomView } from '@/types/api'
import { call } from './client'

export const meetApi = {
  token: (code: string) => call<CallToken>('post', `/meet/${encodeURIComponent(code)}/token`),
  createRoom: (body: CreateMeetingRequest) => call<RoomView>('post', '/meet/rooms', body),
}
