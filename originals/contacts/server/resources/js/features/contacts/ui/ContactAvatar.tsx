import { Avatar } from '@/ui/Avatar'
import { photoUrl } from '../model/display'

type Props = {
  name: string
  size?: number
  photo?: { book: string; uid: string; etag: string } | null
  src?: string | null
}

export function ContactAvatar({ name, size = 32, photo, src }: Props) {
  return <Avatar name={name} size={size} src={src ?? (photo ? photoUrl(photo.book, photo.uid, photo.etag) : null)} />
}
