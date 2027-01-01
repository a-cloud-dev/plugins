const TONGUES: Record<string, string> = {
  english: 'en', american: 'en-US', USenglish: 'en-US', british: 'en-GB', UKenglish: 'en-GB', german: 'de', ngerman: 'de', austrian: 'de-AT', naustrian: 'de-AT', nswissgerman: 'de-CH', french: 'fr', spanish: 'es', italian: 'it', dutch: 'nl', portuguese: 'pt', brazilian: 'pt-BR', polish: 'pl', czech: 'cs', danish: 'da', swedish: 'sv', norsk: 'nb', finnish: 'fi', hungarian: 'hu', turkish: 'tr', russian: 'ru', ukrainian: 'uk', greek: 'el',
}

export function tongueOf(source: string): string {
  const options = /\\usepackage\s*\[([^\]]{0,2000})\]\s*\{babel\}/.exec(source)?.[1]?.split(',') ?? []
  const main = options.map((one) => /^\s*main\s*=\s*(\w+)/.exec(one)?.[1]).find(Boolean) ?? options.at(-1)?.trim() ?? /\\setmainlanguage(?:\[[^\]]{0,500}\])?\{(\w+)\}/.exec(source)?.[1] ?? ''
  return TONGUES[main] ?? ''
}
