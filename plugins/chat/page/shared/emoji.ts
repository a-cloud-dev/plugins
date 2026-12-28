const LIST = `👍 +1 thumbsup|👎 -1 thumbsdown|👀 eyes|✅ white_check_mark check|🎉 tada party|🙌 raised_hands|🙏 pray thanks|❤️ heart|😂 joy|😄 smile|🙂 slightly_smiling_face|😉 wink|😊 blush|😍 heart_eyes|😅 sweat_smile|🤣 rofl|🤔 thinking_face thinking|😎 sunglasses|😢 cry|😭 sob|😡 rage|😱 scream|😴 sleeping|😬 grimacing|🙄 roll_eyes|🤷 shrug|🤦 facepalm|🤝 handshake|👋 wave|👏 clap|💪 muscle|👌 ok_hand|✌️ v|🤞 crossed_fingers|☝️ point_up|👉 point_right|👇 point_down|💯 100|🔥 fire|✨ sparkles|⭐ star|🚀 rocket|💡 bulb|⚡ zap|💥 boom|🐛 bug|🔧 wrench|🔨 hammer|🔒 lock|🔑 key|📌 pushpin pin|📎 paperclip|📅 calendar|📈 chart_up|📉 chart_down|📝 memo|📦 package|📣 mega|🔔 bell|🔕 no_bell|💬 speech_balloon|📞 phone|📧 email|💻 computer|☕ coffee|🍕 pizza|🍰 cake|🍺 beer|🍾 champagne|🌴 palm_tree|🏠 house|🏢 office|🚌 bus|🚗 car|🚲 bike|✈️ airplane|⛵ sailboat|⚓ anchor|🌞 sun|🌧️ rain|❄️ snowflake|🌈 rainbow|🌊 ocean|🐱 cat|🐶 dog|🦄 unicorn|🐢 turtle|🐌 snail|🌱 seedling|🌻 sunflower|🍀 four_leaf_clover|⏰ alarm_clock|⏳ hourglass|❌ x|❓ question|❗ exclamation|⚠️ warning|⛔ no_entry|🛑 stop|➕ plus|🆗 ok|🆕 new|🔴 red_circle|🟡 yellow_circle|🟢 green_circle|🤒 sick|🤖 robot|👻 ghost|💀 skull|💩 poop|🎂 birthday|🎁 gift|🏆 trophy|🥇 first_place|🎯 dart|🎧 headphones|🎵 music`

export type Emoji = { sign: string; names: string[] }

export const EMOJI: Emoji[] = LIST.split('|').map((line) => {
  const [sign = '', ...names] = line.split(' ')
  return { sign, names }
})

const FIRST = ['👍', '❤️', '😂']
const MOST_LETTERS = 32

export const isKnown = (sign: string): boolean => sign.length <= MOST_LETTERS && /\p{Extended_Pictographic}|\p{Regional_Indicator}|\u20E3/u.test(sign)

export const quickOf = (remembered: string): string[] => [...new Set([...remembered.split(' ').filter(isKnown), ...FIRST])].slice(0, FIRST.length)

export function withSign(remembered: string, sign: string): string {
  const quick = quickOf(remembered)
  return (quick.includes(sign) ? quick : [sign, ...quick]).slice(0, FIRST.length).join(' ')
}

const BY_NAME = new Map(EMOJI.flatMap(({ sign, names }) => names.map((name) => [name, sign] as const)))

export const withEmoji = (text: string): string => text.replace(/:([a-z0-9_+-]+):/g, (whole, name: string) => BY_NAME.get(name) ?? whole)

export const findEmoji = (typed: string, most: number): Emoji[] => {
  const wanted = typed.toLowerCase()
  const starts = EMOJI.filter(({ names }) => names.some((name) => name.startsWith(wanted)))
  const holds = EMOJI.filter((one) => !starts.includes(one) && one.names.some((name) => name.includes(wanted)))
  return [...starts, ...holds].slice(0, most)
}
