// Turning numbers, dates and names into text.

export const HOUR_MINUTE: Intl.DateTimeFormatOptions = { hour: "numeric", minute: "2-digit" };

export const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;
export const listed = (...items: unknown[]) => items.filter(Boolean).join(", ");

export const grams = (n: number) => Math.round(n).toLocaleString() + " g";
export const kilograms = (n: number) => (n >= 1000 ? (n / 1000).toFixed(1) + " kg" : grams(n));
export function minutes(n: number) {
  const whole = Math.round(n);
  return whole >= 60 ? `${Math.floor(whole / 60)} h ${whole % 60} min` : whole + " min";
}

/** Today where the reader is, as 2026-12-25. */
export const today = () => Temporal.Now.plainDateISO().toString();

/** How long ago a 2026-12-25 date was, or "" if it isn't a date. */
export function ago(date: string) {
  let days: number;
  try {
    days = Temporal.PlainDate.from(date).until(today()).days;
  } catch {
    return ""; // library.json can be edited by hand
  }
  if (days <= 0) return "today";
  if (days === 1) return "yesterday";
  return days < 60 ? days + " days ago" : Math.round(days / 30) + " months ago";
}

/** A 2026-12-25 date as "Dec 25", with the year only if it isn't this one, or "" if it isn't a date. */
export function dayOf(date: string) {
  try {
    const plain = Temporal.PlainDate.from(date);
    const year = plain.year === Temporal.Now.plainDateISO().year ? undefined : "numeric";
    return plain.toLocaleString([], { month: "short", day: "numeric", year });
  } catch {
    return "";
  }
}

/** The date and time where the reader is, from seconds since 1970. */
const local = (seconds: number) =>
  Temporal.Instant.fromEpochMilliseconds(Math.round(seconds * 1000)).toZonedDateTimeISO(Temporal.Now.timeZoneId());

/** A date from seconds since 1970, with the year only if it isn't this one. */
export function day(seconds: number) {
  const date = local(seconds).toPlainDate();
  const year = date.year === Temporal.Now.plainDateISO().year ? undefined : "numeric";
  return date.toLocaleString([], { month: "short", day: "numeric", year });
}

export const time = (seconds: number) => local(seconds).toPlainTime().toLocaleString([], HOUR_MINUTE);

/** What time it will be in so many minutes: "at 12:26 PM", "tomorrow at 2:10 AM" or "Sunday at 9:00 AM". */
export function doneAt(mins: number) {
  const seconds = Temporal.Now.instant().epochMilliseconds / 1000 + mins * 60;
  const end = local(seconds).toPlainDate();
  const days = Temporal.Now.plainDateISO().until(end).days;
  const date = days === 0 ? "" : days === 1 ? "tomorrow " : end.toLocaleString([], { weekday: "long" }) + " ";
  return `${date}at ${time(seconds)}`;
}

export const when = (seconds: number) => `${day(seconds)}, ${time(seconds)}`;

/** The words of a search box, lowercase. */
export const searchWords = (text: string) => text.toLowerCase().split(/\s+/).filter(Boolean);

/** A name as it looks in an address: "floppy eggs" is "floppy-eggs". */
export const slug = (name: string) => name.trim().replace(/[\s-]+/g, "-");

/** "Parts/lid v2.3mf" is "lid v2". */
export const stem = (path: string) =>
  path
    .split("/")
    .pop()!
    .replace(/\.[^.]+$/, "");
