import { whenOf } from '../../page/shared/clock.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { sizeOf } from '../../page/shared/sizes.ts'
import { useLink, useSave } from './context.ts'
import { Icon } from './icons.tsx'

export function FileList() {
  const { data, t, tell, locale } = useLink()
  const save = useSave()
  const files = data.files ?? []
  if (files.length === 0) return <p className="choose">{t('files.none')}</p>
  return (
    <div className="feed">
      <table className="file-list">
        <thead><tr><th scope="col">{t('files.name')}</th><th scope="col">{t('files.by')}</th><th scope="col">{t('files.when')}</th><th scope="col">{t('files.size')}</th></tr></thead>
        <tbody>
          {files.map((message) => (
            <tr key={message.id}>
              <td><button type="button" className="link" onClick={() => save(message)}><Icon name="file" /> <span className="name">{message.file?.name}</span></button></td>
              <td>{message.name}</td>
              <td><button type="button" className="link plain" title={t('files.show')} onClick={() => tell('go', pathOf(data.room, { at: message.thread ?? message.id, thread: message.thread }))}>{whenOf(message.at, locale)}</button></td>
              <td>{message.file && message.file.size > 0 ? sizeOf(message.file.size) : ''}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
