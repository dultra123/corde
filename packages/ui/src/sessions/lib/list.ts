import type { GameId, SessionType } from "@corde/protocol";
import { PROFILE_GAMES } from "../../lib/games";
import type { SessionRow } from "../../net/sessions-api";

/**
 * The list of recorded sessions, made readable when several games feed it: what is shown, in
 * which groups. Every game restart, every stage, every trip to the pits is a recording: with
 * six games a week that is dozens of rows, half of them without a single lap. So:
 *
 * - a session **without a lap** is set aside unless asked for (the one being recorded always
 *   shows: it has no lap yet, and it is the one the driver looks for);
 * - the list is cut **by day**, the newest first;
 * - a **game** is one tap away, with the number of sessions it holds.
 */

export interface ListFilters {
  /** `""`: every game. */
  game: GameId | "";
  /** `""`: every circuit. */
  track: string;
  /** `""`: every kind of session. */
  type: SessionType | "";
  /** Show the sessions without a lap too. */
  showEmpty: boolean;
}

export const NO_FILTERS: ListFilters = { game: "", track: "", type: "", showEmpty: false };

/** A session in which no lap was completed — and which is not the one being recorded. */
export function isEmptySession(s: SessionRow, liveId: string | null): boolean {
  return s.lap_count === 0 && !(s.id === liveId && s.ended_wall_ms === null);
}

/** The sessions the driver looks at: without the empty ones, unless asked for. */
export function shownSessions(
  all: readonly SessionRow[],
  showEmpty: boolean,
  liveId: string | null,
): SessionRow[] {
  return showEmpty ? [...all] : all.filter((s) => !isEmptySession(s, liveId));
}

/** `shown` narrowed to a game, a circuit, a kind of session. */
export function filterSessions(shown: readonly SessionRow[], f: ListFilters): SessionRow[] {
  return shown.filter(
    (s) =>
      (!f.game || s.game === f.game) &&
      (!f.track || s.track_name === f.track) &&
      (!f.type || s.session_type === f.type),
  );
}

/** The games that have sessions, in the order Corde lists its games, with how many. */
export function gamesOf(shown: readonly SessionRow[]): { game: GameId; count: number }[] {
  const count = new Map<GameId, number>();
  for (const s of shown) count.set(s.game, (count.get(s.game) ?? 0) + 1);
  const rank = (g: GameId) => {
    const i = PROFILE_GAMES.indexOf(g);
    return i < 0 ? PROFILE_GAMES.length : i;
  };
  return [...count]
    .map(([game, n]) => ({ game, count: n }))
    .sort((a, b) => rank(a.game) - rank(b.game) || a.game.localeCompare(b.game));
}

/** The circuits of `rows`, by name (an unnamed one last). */
export function tracksOf(rows: readonly SessionRow[]): string[] {
  return [...new Set(rows.map((s) => s.track_name))].sort(
    (a, b) => Number(a === "") - Number(b === "") || a.localeCompare(b),
  );
}

export interface DayGroup {
  /** Local midnight of the day (ms). */
  day: number;
  rows: SessionRow[];
  /** Laps of the day's sessions. */
  laps: number;
}

function startOfDay(ms: number): number {
  const d = new Date(ms);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
}

/** `rows` (any order) cut by calendar day of the local time zone, newest day and session first. */
export function groupByDay(rows: readonly SessionRow[]): DayGroup[] {
  const days = new Map<number, DayGroup>();
  for (const s of [...rows].sort((a, b) => b.started_wall_ms - a.started_wall_ms)) {
    const day = startOfDay(s.started_wall_ms);
    let g = days.get(day);
    if (!g) {
      g = { day, rows: [], laps: 0 };
      days.set(day, g);
    }
    g.rows.push(s);
    g.laps += s.lap_count;
  }
  return [...days.values()].sort((a, b) => b.day - a.day);
}

/** `dimanche 6 décembre` — with the year when it is not this one; today and yesterday by name. */
export function dayLabel(day: number, lang: "fr" | "en", now: number = Date.now()): string {
  const diff = Math.round((startOfDay(now) - day) / 86_400_000);
  if (diff === 0) return lang === "fr" ? "Aujourd'hui" : "Today";
  if (diff === 1) return lang === "fr" ? "Hier" : "Yesterday";
  const sameYear = new Date(day).getFullYear() === new Date(now).getFullYear();
  const text = new Intl.DateTimeFormat(lang === "fr" ? "fr-FR" : "en-GB", {
    weekday: "long",
    day: "numeric",
    month: "long",
    ...(sameYear ? {} : { year: "numeric" }),
  }).format(new Date(day));
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** `21:04` — the time of day a session started. */
export function clockLabel(ms: number, lang: "fr" | "en"): string {
  return new Intl.DateTimeFormat(lang === "fr" ? "fr-FR" : "en-GB", {
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(ms));
}

/**
 * The session the home page shows as « the last one »: the most recent with a lap — a game
 * opened and closed is not what the driver did last —, or the one being recorded, or, when no
 * session has a lap, the most recent.
 */
export function lastMeaningful(
  rows: readonly SessionRow[],
  liveId: string | null,
): SessionRow | null {
  const sorted = [...rows].sort((a, b) => b.started_wall_ms - a.started_wall_ms);
  return sorted.find((s) => !isEmptySession(s, liveId)) ?? sorted[0] ?? null;
}
