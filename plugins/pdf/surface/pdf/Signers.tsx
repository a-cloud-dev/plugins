import { useWords, type Words } from '../core/words.ts'
import type { Signed } from '../core/signatures.ts'
import { useHost } from './host.ts'
import { dateOf } from './rails/Comments.tsx'

const RANGES: Record<Signed['kind'], Words> = {
  whole: ['The whole file, as it was opened', 'Die ganze Datei, so wie sie geöffnet wurde'],
  later: ['An older state. Something was added after it, such as a comment or another signature', 'Einen älteren Stand. Danach kam etwas dazu, etwa ein Kommentar oder eine weitere Signatur'],
  odd: ['Unclear. The file does not say it the usual way, be careful', 'Unklar. Die Datei gibt es nicht wie üblich an, sei vorsichtig'],
}

export function Signers() {
  const { session } = useHost()
  const say = useWords()
  if (session.signatures.length === 0) return null
  return (
    <section className="whole signers" aria-label={say(['Signatures', 'Signaturen'])}>
      <p>
        <b>{say(['Signatures: not checked', 'Signaturen: nicht geprüft'])}</b> {say(['This is what the file says about itself. Anyone can write any name there. If it matters, check it with a program made for it.', 'Das sagt die Datei über sich selbst. Dort kann jeder jeden Namen eintragen. Wenn es darauf ankommt, prüfe sie mit einem Programm dafür.'])}
      </p>
      {session.signatures.map((signed, at) => {
        const facts: readonly [Words, string | null][] = [
          [signed.stamp ? ['Time stamp of', 'Zeitstempel von'] : ['Signed by', 'Signiert von'], signed.name ?? say(['No name given', 'Ohne Namen'])],
          [['Certificate from', 'Zertifikat von'], signed.issuer === signed.name && signed.issuer ? say(['The same name, nobody else vouches for it', 'Demselben Namen, niemand sonst bürgt dafür']) : signed.issuer],
          [['Time', 'Zeit'], dateOf(signed.at, say(['en', 'de'])) || null],
          [['Reason', 'Grund'], signed.reason],
          [['Place', 'Ort'], signed.place],
          [['Covers', 'Umfasst'], say(RANGES[signed.kind])],
        ]
        return (
          <dl key={at} className="facts">
            {facts.map(([words, value]) =>
              value ? (
                <div key={words[0]}>
                  <dt>{say(words)}</dt>
                  <dd>{value}</dd>
                </div>
              ) : null,
            )}
          </dl>
        )
      })}
    </section>
  )
}
