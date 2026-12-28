const DAY_MS = 24 * 60 * 60 * 1000
const MINUTE_MS = 60 * 1000
/** Closer than this and a weekday says it best. */
const DAYS_IN_WEEK = 7

/** `Never`, `Just now`, `14:02`, `Yesterday`, `3 days ago`, then a date. */
export function when(iso: string | null, now = new Date()): string {
  if (!iso) return 'Never'
  const date = new Date(iso)
  const days = daysBetween(date, now)
  if (days <= 0) {
    if (now.getTime() - date.getTime() < MINUTE_MS) return 'Just now'
    return date.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })
  }
  if (days === 1) return 'Yesterday'
  if (days < DAYS_IN_WEEK) return `${days} days ago`
  return calendarDate(date, now)
}

export function isToday(iso: string | null, now = new Date()): boolean {
  return iso !== null && daysBetween(new Date(iso), now) === 0
}

/** A day still to come: `today`, `Friday`, or `28 Dec`. */
export function upcomingDay(iso: string, now = new Date()): string {
  const date = new Date(iso)
  const days = daysBetween(now, date)
  if (days <= 0) return 'today'
  if (days < DAYS_IN_WEEK) return date.toLocaleDateString('en', { weekday: 'long' })
  return calendarDate(date, now)
}

function calendarDate(date: Date, now: Date): string {
  const isThisYear = date.getFullYear() === now.getFullYear()
  const year = isThisYear ? undefined : 'numeric'
  return date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year })
}

/** Counted from midnight to midnight, so clocks going forward don't matter. */
function daysBetween(earlier: Date, later: Date): number {
  return Math.round((midnight(later) - midnight(earlier)) / DAY_MS)
}

function midnight(date: Date): number {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime()
}
