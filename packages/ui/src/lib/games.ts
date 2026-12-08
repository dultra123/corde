import type { GameId } from "@corde/protocol";

/**
 * The games Corde reads (ADR 0020). Corde finds the running game by itself; these are the
 * names it shows. A game is listed here once its adapter exists — the others of the
 * protocol are plans.
 */
const NAMES: Partial<Record<GameId, { name: string; short: string }>> = {
  lmu: { name: "Le Mans Ultimate", short: "LMU" },
  rfactor2: { name: "rFactor 2", short: "rF2" },
  acc: { name: "Assetto Corsa Competizione", short: "ACC" },
  ac: { name: "Assetto Corsa", short: "AC" },
  ac_evo: { name: "Assetto Corsa EVO", short: "AC EVO" },
  ac_rally: { name: "Assetto Corsa Rally", short: "AC Rally" },
  iracing: { name: "iRacing", short: "iRacing" },
  dirt_rally2: { name: "DiRT Rally 2.0", short: "DR2" },
};

/** The full name of a game, « » for the simulator and what is not known. */
export function gameName(id: GameId | null | undefined): string {
  return (id && NAMES[id]?.name) || "";
}

/** The short name of a game (a tag in a list), « » when there is none. */
export function gameShort(id: GameId | null | undefined): string {
  return (id && NAMES[id]?.short) || "";
}

/** Read by Corde, but not checked against the running game yet: said wherever it shows. */
export function isExperimentalGame(id: GameId | null | undefined): boolean {
  return (
    id === "rfactor2" ||
    id === "acc" ||
    id === "ac" ||
    id === "ac_evo" ||
    id === "ac_rally" ||
    id === "iracing" ||
    id === "dirt_rally2"
  );
}

/**
 * The race engineer proposes setup changes for this game. Its knowledge (parameters, setup
 * files) is Le Mans Ultimate's; the simulator plays a Le Mans Ultimate session.
 */
export function hasSetupEngineer(id: GameId | null | undefined): boolean {
  return id === "lmu" || id === "sim" || id === "unknown" || id == null;
}

/**
 * What a game publishes while driving, as far as the interface of departure is concerned: a
 * widget or a page that would stay empty is left out of what Corde proposes for that game
 * (the pilot can always add it). Everything is taken as published for a game not listed.
 */
export interface GameTraits {
  /** Tyre temperatures, pressures and wear that move while driving. */
  tyres: boolean;
  /** Brake temperatures. */
  brakes: boolean;
  /** The other cars: places, laps, times. */
  standings: boolean;
  /** Gaps to the cars around. */
  gaps: boolean;
  /** Driver aids and their levels (traction control, ABS, engine map). */
  electronics: boolean;
}

const EVERYTHING: GameTraits = {
  tyres: true,
  brakes: true,
  standings: true,
  gaps: true,
  electronics: true,
};

const TRAITS: Partial<Record<GameId, Partial<GameTraits>>> = {
  // Everything Le Mans Ultimate inherited, but not the levels of the driver aids.
  rfactor2: { electronics: false },
  // The pages of the game name no other driver; the gaps ahead and behind are there.
  acc: { standings: false },
  // The game publishes its own car only, and no level of the driver aids.
  ac: { standings: false, gaps: false, electronics: false },
  // The other cars are only placed on the map; the gaps ahead and behind are there.
  ac_evo: { standings: false },
  // A stage is driven alone, and the cars have no levels of driver aids to show.
  ac_rally: { standings: false, gaps: false, electronics: false },
  // Tyres are only measured at a stop in the pits, brakes never.
  iracing: { tyres: false, brakes: false },
  // A stage is driven alone; the packets of the game hold the brakes' temperatures, but
  // neither the tyres' nor any driver aid.
  dirt_rally2: { tyres: false, standings: false, gaps: false, electronics: false },
};

export function gameTraits(id: GameId | null | undefined): GameTraits {
  return { ...EVERYTHING, ...(id ? TRAITS[id] : undefined) };
}

/** The games that have an interface of their own (those Corde reads, in the order shown). */
export const PROFILE_GAMES: readonly GameId[] = [
  "lmu",
  "rfactor2",
  "acc",
  "ac",
  "ac_evo",
  "ac_rally",
  "iracing",
  "dirt_rally2",
];

/**
 * A game whose « circuit » is a stage driven from a start line to a finish line: its map is
 * a line, not a loop.
 */
export function isPointToPoint(id: GameId | null | undefined): boolean {
  return id === "ac_rally" || id === "dirt_rally2";
}

/**
 * The game a profile is kept for: the game itself; the simulator plays Le Mans Ultimate;
 * `null` for what is not a game Corde reads.
 */
export function profileGame(id: GameId | null | undefined): GameId | null {
  if (id === "sim") return "lmu";
  return id && PROFILE_GAMES.includes(id) ? id : null;
}
