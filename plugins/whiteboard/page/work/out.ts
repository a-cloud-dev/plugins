import { useCall, useFormat, useState, useT, type Act, type Json } from '@a-cloud/ui'
import { post } from '../generated.ts'

type Asked = { [key: string]: Json }
type Made = { upload: string; way: string }

export function useOut({ file, name, act }: { file: string; name: string; act: Act }) {
  const t = useT()
  const { fill } = useFormat()
  const call = useCall()
  const [made, setMade] = useState<Made | null>(null)
  const [asked, setAsked] = useState(0)
  const take = ({ upload, way }: Asked) => {
    if (typeof upload === 'string' && typeof way === 'string') setMade({ upload, way })
  }
  const choose = async (folder: string) => {
    if (!made) return
    setMade(null)
    const { data } = await call('post', post(`/edit/${file}/export`), { name: name.replace(/\.excalidraw$/i, ''), ending: made.way, folder }, { files: [made.upload] })
    if (typeof data === 'string') return act.say(fill('out.kept', { name: data }))
    act.say(t('folder.refused'))
    setAsked((before) => before + 1)
    setMade(made)
  }
  return { asked, isOpen: made !== null, take, choose, leave: () => setMade(null) }
}
