import { FolderOpen, MonitorUp } from 'lucide-react'
import { useWords } from '../../core/words.ts'
import { useHost } from '../host.ts'
import { fromFiles, pickedFiles, type Picked } from '../picked.ts'

type Props = { kind: 'pdf' | 'any'; several?: boolean; off?: boolean; role?: 'menuitem'; onPicked: (files: Picked[]) => void }

const ACCEPT = { pdf: 'application/pdf', any: 'application/pdf,image/png,image/jpeg' }

export function Sources({ kind, several = false, off = false, role, onPicked }: Props) {
  const { surface, session } = useHost()
  const say = useWords()
  const take = (picked: Promise<Picked[]>) => void picked.then((files) => files.length > 0 && onPicked(files), (cause: unknown) => session.refuse(cause))
  return (
    <>
      <button type="button" role={role} disabled={off} onClick={() => take(fromFiles(surface, kind))}>
        <FolderOpen size={16} aria-hidden />
        {say(['From Files', 'Aus Dateien'])}
      </button>
      <button type="button" role={role} disabled={off} onClick={() => take(pickedFiles(ACCEPT[kind], several))}>
        <MonitorUp size={16} aria-hidden />
        {say(['From this device', 'Von diesem Gerät'])}
      </button>
    </>
  )
}
