export function dayNumberOfMinute(minute: number): number {
  return Math.floor(minute / 1440)
}

export function minuteOfDayOf(minute: number): number {
  return minute - dayNumberOfMinute(minute) * 1440
}
