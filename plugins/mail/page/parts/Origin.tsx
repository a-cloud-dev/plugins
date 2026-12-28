import { Callout, Text, useT } from '@a-cloud/ui'
import type { Origin } from '../generated.ts'
import { domainTitle, fill } from '../shared/format.ts'

export function OriginFacts({ origin }: { origin: Origin }) {
  const t = useT()
  const lines = [
    origin.mailed ? fill(t('origin.mailed'), { domain: domainTitle(origin.mailed) }) : '',
    origin.signed ? fill(t('origin.signed'), { domain: domainTitle(origin.signed) }) : '',
    origin.open ? t('origin.open') : '',
  ]
  return <>{lines.filter(Boolean).map((line) => <Text key={line} tone="muted" size="small">{line}</Text>)}</>
}

export function Forged({ origin }: { origin: Origin }) {
  const t = useT()
  const domain = domainTitle(origin.from)
  return <Callout tone="danger" title={fill(t('origin.forged'), { domain })}><Text>{fill(t('origin.forged.text'), { domain })}</Text></Callout>
}
