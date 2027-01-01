import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { loadingOf } from '../tex/loading.ts'
import { useAround } from '../ui/around.ts'

export function Waiting() {
  const { work, runner } = useAround()
  const { isBusy, load, fault } = useStore(runner.state)
  const say = useWords()
  if (isBusy && load)
    return (
      <div className="quiet">
        <p>{say(['The typesetter and the packages of this document come to this device.', 'Der Setzer und die Pakete dieses Dokuments kommen auf dieses Gerät.'])}</p>
        <progress className="loading" value={load.loaded} max={load.total} aria-label={say(['Loading', 'Wird geladen'])} />
        <p>{say(loadingOf(load, work.surface.theme.locale))}</p>
      </div>
    )
  if (isBusy) return <p className="quiet">{say(['Your page is being set.', 'Deine Seite wird gesetzt.'])}</p>
  return (
    <div className="quiet">
      <p>{fault === 'unloaded' ? say(['The typesetter could not be loaded. Check your connection.', 'Der Setzer ließ sich nicht laden. Prüfe deine Verbindung.']) : say(['The finished page will stand here.', 'Hier steht gleich die fertige Seite.'])}</p>
      <button type="button" className="ac-button ac-filled" onClick={() => void runner.run()}>
        {say(['Typeset', 'Setzen'])}
      </button>
    </div>
  )
}
