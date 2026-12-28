import { Lock, LockOpen } from 'lucide-react'
import type { Relocked } from '../core/relock.ts'
import type { Saving } from '../core/saving.ts'
import type { Session } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { text } from '../ui/fields.ts'
import type { FormSpec } from '../ui/FormDialog.tsx'

const LOCKABLE = /\.(do[ct][xm]|xl[st][xm]|p[op]t[xm]|pps[xm]|ott|odt)$/i
const LONGEST = 255

const REFUSED: Partial<Record<Relocked, Words>> = {
  others: ['Someone else has this file open, or you have it open in a second window. Everyone else must close it first.', 'Jemand anderes hat diese Datei gerade offen, oder du hast sie in einem zweiten Fenster offen. Erst müssen alle anderen sie schließen.'],
  failed: ['That did not work, the file is unchanged. Please try again in a moment.', 'Das hat nicht geklappt, die Datei ist unverändert. Bitte versuche es gleich noch einmal.'],
}
const DIFFERENT: Words = ['The two passwords differ.', 'Die beiden Kennwörter sind verschieden.']
const LONG: Words = [`A password has at most ${LONGEST} characters.`, `Ein Kennwort hat höchstens ${LONGEST} Zeichen.`]
const NEW: Words = [
  'A lost password cannot be recovered, and without it nobody can open the file. Earlier versions of the file can still be opened without the new password.',
  'Ein verlorenes Kennwort lässt sich nicht wiederherstellen, und ohne es kann niemand die Datei öffnen. Frühere Versionen der Datei lassen sich weiter ohne das neue Kennwort öffnen.',
]
const GONE: Words = ['After that, everyone who gets the file can open it.', 'Danach kann jeder, der die Datei bekommt, sie öffnen.']

type Props = { session: Session; saving: Saving; name: string; readOnly: boolean; ask: (spec: FormSpec) => Promise<void> }

export function Protection({ session, saving, name, readOnly, ask }: Props) {
  const say = useWords()
  const isLocked = useStore(session.lock, ({ word }) => word !== null)
  if (!LOCKABLE.test(name) || (readOnly && !isLocked)) return null
  const turn = async (word: string | null): Promise<string | null> => {
    const { word: before } = session.lock.get()
    const done = await saving.relock(
      () => session.protect(word),
      () => session.protect(before),
    )
    if (done === 'saved') session.lock.set({ word })
    const refused = REFUSED[done]
    return refused ? say(refused) : null
  }
  const choose: FormSpec = {
    words: isLocked ? ['Change password', 'Kennwort ändern'] : ['Encrypt with a password', 'Mit Kennwort verschlüsseln'],
    submit: isLocked ? ['Change', 'Ändern'] : ['Encrypt', 'Verschlüsseln'],
    note: NEW,
    start: { password: '', again: '' },
    fields: [text('password', ['Password', 'Kennwort'], { secret: true }), text('again', ['Password once more', 'Kennwort wiederholen'], { secret: true })],
    done: async ({ password, again }) => {
      const word = String(password ?? '')
      if (word === '') return ''
      if (word.length > LONGEST) return say(LONG)
      return word === again ? turn(word) : say(DIFFERENT)
    },
  }
  const remove: FormSpec = { words: ['Remove password', 'Kennwort entfernen'], submit: ['Remove', 'Entfernen'], note: GONE, danger: true, start: {}, fields: [], done: () => turn(null) }
  return (
    <section>
      <h3>{say(['Protection', 'Schutz'])}</h3>
      <p className="soft">{say(isLocked ? ['This file can only be opened with its password.', 'Diese Datei lässt sich nur mit ihrem Kennwort öffnen.'] : ['Everyone who gets this file can open it.', 'Jeder, der diese Datei bekommt, kann sie öffnen.'])}</p>
      {readOnly ? null : (
        <p className="actions">
          <button type="button" className="ac-button" onClick={() => void ask(choose)}>
            <Lock size={16} aria-hidden />
            {say(isLocked ? ['Change password…', 'Kennwort ändern …'] : ['Encrypt with a password…', 'Mit Kennwort verschlüsseln …'])}
          </button>
          {isLocked ? (
            <button type="button" className="ac-button" onClick={() => void ask(remove)}>
              <LockOpen size={16} aria-hidden />
              {say(['Remove password…', 'Kennwort entfernen …'])}
            </button>
          ) : null}
        </p>
      )}
    </section>
  )
}
