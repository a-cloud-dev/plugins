import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import type { Session } from '../tools/session.ts'
import { SignButton } from './Button.tsx'

export function Zoom({ session: { editor } }: { session: Session }) {
  const say = useWords()
  const percent = useStore(editor.store, ({ view }) => Math.round(view.zoom * 100))
  return (
    <div className="tray zoom" role="group" aria-label={say(['Size of the view', 'Größe der Ansicht'])}>
      <SignButton words={['Show everything', 'Alles zeigen']} sign="whole" keys="Shift+1" onPress={() => editor.show()} />
      <SignButton words={['Smaller', 'Kleiner']} sign="zoom-out" keys="Mod+-" onPress={() => editor.zoom(0.8)} />
      <button type="button" className="ac-button ac-text percent" title={say(['Back to 100 %', 'Zurück auf 100 %'])} onClick={() => editor.zoom(1 / editor.stage.view.zoom)}>
        {percent} %
      </button>
      <SignButton words={['Larger', 'Größer']} sign="zoom-in" keys="Mod++" onPress={() => editor.zoom(1.25)} />
    </div>
  )
}
