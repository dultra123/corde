import type { GameId } from "@corde/protocol";
import { describe, expect, it } from "vitest";
import type { SessionRow } from "../../net/sessions-api";
import {
  clockLabel,
  dayLabel,
  filterSessions,
  gamesOf,
  groupByDay,
  isEmptySession,
  lastMeaningful,
  NO_FILTERS,
  shownSessions,
  tracksOf,
} from "./list";

const at = (day: number, h: number, m = 0) => new Date(2026, 11, day, h, m).getTime();

function row(
  id: string,
  game: GameId,
  track: string,
  started: number,
  laps: number,
  over: Partial<SessionRow> = {},
): SessionRow {
  return {
    id,
    game,
    track_name: track,
    track_length_m: 5000,
    session_type: "practice",
    session_index: 0,
    started_wall_ms: started,
    ended_wall_ms: started + 600_000,
    player_name: "",
    vehicle_name: "",
    vehicle_model: "",
    vehicle_class: "unknown",
    class_name: "",
    server_name: "",
    is_multiplayer: false,
    game_version: null,
    source: "test",
    record_rate_hz: 50,
    sample_count: 1000,
    lap_count: laps,
    best_lap_s: laps > 0 ? 100 : null,
    weather: {} as SessionRow["weather"],
    notes: null,
    ...over,
  };
}

/** An evening like the owner's: three games, restarts, a stage left. */
const ROWS: SessionRow[] = [
  row("r4", "lmu", "Imola", at(3, 22, 6), 17, { session_type: "race" }),
  row("r3", "lmu", "Imola", at(3, 21, 52), 5, { session_type: "qualify" }),
  row("e3", "ac_evo", "Spa — GP", at(3, 18, 54), 1),
  row("e2", "ac_evo", "Spa — GP", at(3, 18, 46), 0),
  row("y2", "ac_rally", "", at(3, 18, 16), 0),
  row("y1", "ac_rally", "Suède", at(3, 18, 2), 5),
  row("e1", "ac_evo", "Nurburgring", at(2, 23, 0), 0),
  row("i1", "iracing", "Spa", at(2, 20, 0), 0),
];

describe("the list of sessions", () => {
  it("sets the sessions without a lap aside, except the one being recorded", () => {
    expect(shownSessions(ROWS, false, null).map((s) => s.id)).toEqual(["r4", "r3", "e3", "y1"]);
    expect(shownSessions(ROWS, true, null)).toHaveLength(8);
    const live = row("now", "lmu", "Imola", at(4, 10), 0, { ended_wall_ms: null });
    expect(isEmptySession(live, "now")).toBe(false);
    expect(isEmptySession(live, null)).toBe(true);
    // Closed since: no lap is no lap.
    expect(isEmptySession({ ...live, ended_wall_ms: at(4, 11) }, "now")).toBe(true);
    expect(shownSessions([live, ...ROWS], false, "now")[0]?.id).toBe("now");
  });

  it("counts the games in Corde's own order", () => {
    expect(gamesOf(shownSessions(ROWS, false, null))).toEqual([
      { game: "lmu", count: 2 },
      { game: "ac_evo", count: 1 },
      { game: "ac_rally", count: 1 },
    ]);
    expect(gamesOf(ROWS).map((g) => `${g.game} ${g.count}`)).toEqual([
      "lmu 2",
      "ac_evo 3",
      "ac_rally 2",
      "iracing 1",
    ]);
    expect(gamesOf([])).toEqual([]);
  });

  it("narrows to a game, a circuit, a kind", () => {
    const shown = shownSessions(ROWS, true, null);
    expect(filterSessions(shown, NO_FILTERS)).toHaveLength(8);
    expect(filterSessions(shown, { ...NO_FILTERS, game: "ac_evo" }).map((s) => s.id)).toEqual([
      "e3",
      "e2",
      "e1",
    ]);
    expect(
      filterSessions(shown, { ...NO_FILTERS, game: "lmu", type: "race" }).map((s) => s.id),
    ).toEqual(["r4"]);
    expect(filterSessions(shown, { ...NO_FILTERS, track: "Spa" }).map((s) => s.id)).toEqual(["i1"]);
    // An unnamed circuit comes last in the choices.
    expect(tracksOf(shown)).toEqual(["Imola", "Nurburgring", "Spa", "Spa — GP", "Suède", ""]);
  });

  it("cuts the list by day, the newest first", () => {
    const groups = groupByDay([...ROWS].reverse());
    expect(groups.map((g) => [new Date(g.day).getDate(), g.rows.map((s) => s.id), g.laps])).toEqual(
      [
        [3, ["r4", "r3", "e3", "e2", "y2", "y1"], 28],
        [2, ["e1", "i1"], 0],
      ],
    );
    expect(groupByDay([])).toEqual([]);
  });

  it("names a day the way one says it", () => {
    const now = at(4, 9);
    expect(dayLabel(groupByDay(ROWS)[0]?.day ?? 0, "fr", now)).toBe("Hier");
    expect(dayLabel(at(4, 0), "fr", now)).toBe("Aujourd'hui");
    expect(dayLabel(at(4, 0), "en", now)).toBe("Today");
    expect(dayLabel(at(2, 0), "fr", now)).toBe("Mercredi 2 décembre");
    expect(dayLabel(at(2, 0), "en", now)).toBe("Wednesday 2 December");
    expect(dayLabel(new Date(2025, 10, 4).getTime(), "fr", now)).toBe("Mardi 4 novembre 2025");
    expect(clockLabel(at(3, 9, 5), "fr")).toBe("09:05");
  });

  it("takes as the last session the last one that was driven", () => {
    // The most recent recording is a game opened and closed: not that one.
    const rows = [row("z", "ac_evo", "Spa — GP", at(4, 8), 0), ...ROWS];
    expect(lastMeaningful(rows, null)?.id).toBe("r4");
    // Unless it is being recorded right now.
    const live = row("now", "ac_evo", "Spa — GP", at(4, 9), 0, { ended_wall_ms: null });
    expect(lastMeaningful([live, ...rows], "now")?.id).toBe("now");
    // Nothing driven yet: the most recent, rather than nothing.
    expect(lastMeaningful([ROWS[6], ROWS[7]] as SessionRow[], null)?.id).toBe("e1");
    expect(lastMeaningful([], null)).toBeNull();
  });
});
