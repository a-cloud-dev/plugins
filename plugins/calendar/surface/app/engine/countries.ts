const CODES = `
  AD AG AI AL AM AO AR AT AU AW AX BA BB BD BE BF BG BH BI BJ BL BM BO BQ BR BS BW BY BZ CA
  CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG ER ES ET
  FI FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GT GW GY HK HN HR HT HU ID IE IM
  IQ IS IT JE JM JP KE KH KI KM KN KR KY KZ LC LI LR LS LT LU LV LY MA MC MD ME MF MG MH MK
  ML MN MP MQ MR MS MT MW MX MZ NA NC NE NF NG NI NL NO NR NU NZ PA PE PF PG PH PL PM PN PR
  PT PW PY RO RS RU RW SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TG
  TK TN TO TR TT TV TZ UA UG US UY VA VC VE VG VI VN VU WF WS YE ZA ZM ZW
`

export type Country = { value: string; label: string; text: string }

export function countries(locale: string): Country[] {
  const names = new Intl.DisplayNames([locale], { type: 'region' })
  return CODES.trim()
    .split(/\s+/)
    .map((code) => {
      const name = names.of(code) ?? code
      return { value: code, label: name, text: name }
    })
    .sort((one, other) => one.label.localeCompare(other.label, locale))
}

export function homeCountry(languages: readonly string[], zone: string): string {
  const known = new Set(CODES.trim().split(/\s+/))
  const near = NEAR[zone]
  if (near) return near
  const spoken = languages.map((language) => new Intl.Locale(language).region).find((region) => region !== undefined && known.has(region))
  return spoken ?? ''
}

const NEAR: Record<string, string> = {
  'Europe/Berlin': 'DE',
  'Europe/Vienna': 'AT',
  'Europe/Zurich': 'CH',
  'Europe/Vaduz': 'LI',
  'Europe/Luxembourg': 'LU',
  'Europe/Paris': 'FR',
  'Europe/Madrid': 'ES',
  'Europe/Rome': 'IT',
  'Europe/Amsterdam': 'NL',
  'Europe/Brussels': 'BE',
  'Europe/Warsaw': 'PL',
  'Europe/Prague': 'CZ',
  'Europe/Copenhagen': 'DK',
  'Europe/London': 'GB',
  'Europe/Dublin': 'IE',
}
