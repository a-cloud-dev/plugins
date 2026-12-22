import { Head } from '@inertiajs/react'
import { MeetRoom } from '@/features/meet'
import type { MeetAccess, RoomView } from '@/types/api'
import { useT } from '@/i18n'

export default function Room({ room, access }: { room: RoomView; access: MeetAccess }) {
  const t = useT()
  return (
    <>
      <Head title={room.title || t('app.meet')} />
      <MeetRoom room={room} access={access} />
    </>
  )
}
