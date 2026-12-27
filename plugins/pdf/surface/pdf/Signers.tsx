import { useWords, type Words } from '../core/words.ts'
import type { Signed } from '../core/signatures.ts'
import type { Check } from '../core/unchanged.ts'
import { useHost, useSession } from './host.ts'
import { dateOf } from './rails/Comments.tsx'

const RANGES: Record<Signed['kind'], Words> = {
  whole: ['The whole file, as it was opened', 'Die ganze Datei, so wie sie geöffnet wurde'],
  later: ['An older state. Something was added after it, such as a comment or another signature', 'Einen älteren Stand. Danach kam etwas dazu, etwa ein Kommentar oder eine weitere Signatur'],
  odd: ['Unclear. The file does not say it the usual way, be careful', 'Unklar. Die Datei gibt es nicht wie üblich an, sei vorsichtig'],
}

const CHECKS: Record<Check, Words> = {
  same: ['Unchanged since the signature', 'Seit der Unterschrift unverändert'],
  changed: ['Does not match the signature. It was changed or damaged, do not rely on it', 'Passt nicht zur Unterschrift. Er wurde geändert oder beschädigt, verlass dich nicht darauf'],
  open: ['Could not be checked here', 'Lässt sich hier nicht prüfen'],
}

export function Signers() {
  const { session } = useHost()
  const say = useWords()
  const checks = useSession((state) => state.checks)
  if (session.signatures.length === 0) return null
  return (
    <section className="whole signers" aria-label={say(['Signatures', 'Signaturen'])}>
      <p>
        <b>{say(['Who signed is not checked.', 'Wer unterschrieben hat, ist nicht geprüft.'])}</b> {say(['Anyone can make a certificate with any name. Checked is only whether the signed content is still the same. If it matters, ask the person, or use a program made for it.', 'Jeder kann ein Zertifikat mit jedem Namen anlegen. Geprüft wird nur, ob der unterschriebene Inhalt noch derselbe ist. Wenn es darauf ankommt, frag die Person oder nimm ein Programm dafür.'])}
      </p>
      {session.signatures.map((signed, at) => {
        const facts: readonly [Words, string | null][] = [
          [signed.stamp ? ['Time stamp of', 'Zeitstempel von'] : ['Signed by', 'Signiert von'], signed.name ?? say(['No name given', 'Ohne Namen'])],
          [['Certificate from', 'Zertifikat von'], signed.issuer === signed.name && signed.issuer ? say(['The same name, nobody else vouches for it', 'Demselben Namen, niemand sonst bürgt dafür']) : signed.issuer],
          [['Time', 'Zeit'], dateOf(signed.at, say(['en', 'de'])) || null],
          [['Reason', 'Grund'], signed.reason],
          [['Place', 'Ort'], signed.place],
          [['Covers', 'Umfasst'], say(RANGES[signed.kind])],
          [['Signed content', 'Unterschriebener Inhalt'], say(checks ? CHECKS[checks[at] ?? 'open'] : ['Being checked …', 'Wird geprüft …'])],
        ]
        return (
          <dl key={at} className="facts" data-check={checks?.[at]}>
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
