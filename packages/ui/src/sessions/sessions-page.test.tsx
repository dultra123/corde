import type { GameId } from "@corde/protocol";
import { act, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SessionRow } from "../net/sessions-api";
import { useRecording } from "../store/recording";
import { useSettings } from "../store/settings";
import { SessionsPage } from "./SessionsPage";

/**
 * The list of sessions with several games (the owner's own list, December 2026: 73 recordings
 * in three weeks, 35 of them without a lap): what is shown first, what one tap changes, and
 * that nothing is deleted without the driver's click.
 */

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const at = (day: number, h: number, m = 0) => new Date(2026, 11, day, h, m).getTime();

function row(id: string, game: GameId, track: string, started: number, laps: number): SessionRow {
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
    vehicle_model: "BMW M4 LMGT3",
    vehicle_class: "unknown",
    class_name: "",
    server_name: "",
    is_multiplayer: false,
    game_version: null,
    source: "test",
    record_rate_hz: 50,
    sample_count: 1000,
    lap_count: laps,
    best_lap_s: laps > 0 ? 105.8 : null,
    weather: {} as SessionRow["weather"],
    notes: null,
  };
}

const ROWS: SessionRow[] = [
  row("r4", "lmu", "Imola", at(3, 22, 6), 17),
  row("e3", "ac_evo", "Spa — GP", at(3, 18, 54), 1),
  row("e2", "ac_evo", "Spa — GP", at(3, 18, 46), 0),
  row("y2", "ac_rally", "", at(3, 18, 16), 0),
  row("y1", "ac_rally", "Suède", at(3, 18, 2), 5),
  row("e1", "ac_evo", "Nurburgring", at(2, 23, 0), 0),
];

let rows: SessionRow[] = [];
let deleted: string[] = [];
let failing: string[] = [];

function render(node: ReactNode): { div: HTMLDivElement; unmount: () => void } {
  const div = document.createElement("div");
  document.body.append(div);
  const root = createRoot(div);
  act(() => root.render(node));
  return {
    div,
    unmount: () => {
      act(() => root.unmount());
      div.remove();
    },
  };
}

/** Lets the pending requests answer and the page draw. */
async function settle() {
  for (let i = 0; i < 5; i += 1) {
    await act(async () => {
      await new Promise((r) => setTimeout(r, 0));
    });
  }
}

const text = (el: Element | null | undefined) => el?.textContent?.replace(/\s+/g, " ").trim() ?? "";
const tracks = (div: HTMLElement) => [...div.querySelectorAll(".c-track")].map((e) => text(e));
const chips = (div: HTMLElement) => [...div.querySelectorAll(".sessions-games .seg-btn")].map(text);

beforeEach(() => {
  rows = [...ROWS];
  deleted = [];
  failing = [];
  localStorage.clear();
  useSettings.setState({ lang: "fr" });
  useRecording.setState({ status: null });
  if (!HTMLDialogElement.prototype.showModal) {
    HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
      this.open = true;
    };
    HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
      this.open = false;
      this.dispatchEvent(new Event("close"));
    };
  }
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      const json = (body: unknown, status = 200) =>
        new Response(JSON.stringify(body), {
          status,
          headers: { "Content-Type": "application/json" },
        });
      if (init?.method === "DELETE") {
        const id = decodeURIComponent(url.split("/api/sessions/")[1] ?? "");
        if (failing.includes(id)) return json({ error: "busy" }, 409);
        deleted.push(id);
        rows = rows.filter((r) => r.id !== id);
        return new Response(null, { status: 204 });
      }
      if (url.includes("/api/sessions")) return json(rows);
      if (url.includes("/api/storage")) {
        return json({
          sessions: rows.length,
          files: 12,
          total_bytes: 1e6,
          samples_bytes: 9e5,
          db_bytes: 1e5,
          path: "/data",
        });
      }
      if (url.includes("/api/recording")) return json({ recording: false });
      return json({});
    }),
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("the list of sessions", () => {
  it("shows what was driven, by day, and says how much it sets aside", async () => {
    const { div, unmount } = render(<SessionsPage />);
    await settle();
    expect(text(div.querySelector(".page-subtitle"))).toBe("3 sessions · 3 sans tour, masquées");
    expect(tracks(div)).toEqual(["Imola", "Spa — GP", "Suède"]);
    // One day here: the second of December only held a session without a lap.
    const days = [...div.querySelectorAll(".sessions-day")];
    expect(days).toHaveLength(1);
    expect(text(days[0]?.querySelector(".sessions-day-sum"))).toBe("3 sessions · 23 tours");
    // Each row says its game, by a name one recognises; the time, not the whole date again.
    expect([...div.querySelectorAll(".gametag")].map(text)).toEqual(["LMU", "AC EVO", "AC Rally"]);
    expect(div.querySelector(".gametag")?.getAttribute("title")).toBe("Le Mans Ultimate");
    expect([...div.querySelectorAll(".c-time a")].map(text)).toEqual(["22:06", "18:54", "18:02"]);
    expect(chips(div)).toEqual(["Tous 3", "LMU 1", "AC EVO 1", "AC Rally 1"]);
    unmount();
  });

  it("narrows to a game in one tap", async () => {
    const { div, unmount } = render(<SessionsPage />);
    await settle();
    const evo = [...div.querySelectorAll<HTMLButtonElement>(".sessions-games .seg-btn")][2];
    act(() => evo?.click());
    expect(tracks(div)).toEqual(["Spa — GP"]);
    expect(evo?.getAttribute("aria-pressed")).toBe("true");
    // The circuits offered are those of that game.
    const options = [...div.querySelectorAll(".filters select")][0]?.querySelectorAll("option");
    expect([...(options ?? [])].map(text)).toEqual(["Tous les circuits", "Spa — GP"]);
    unmount();
  });

  it("shows the sessions without a lap when asked, and remembers it", async () => {
    const first = render(<SessionsPage />);
    await settle();
    const toggle = first.div.querySelector<HTMLInputElement>(".sessions-empty-switch input");
    expect(text(toggle?.parentElement)).toBe("Afficher aussi les sessions sans tour (3)");
    act(() => toggle?.click());
    expect(text(first.div.querySelector(".page-subtitle"))).toBe("6 sessions");
    // A session without a circuit name says so, instead of an empty cell.
    expect(tracks(first.div)).toEqual([
      "Imola",
      "Spa — GP",
      "Spa — GP",
      "Circuit inconnu",
      "Suède",
      "Nurburgring",
    ]);
    expect(first.div.querySelectorAll(".sessions-day")).toHaveLength(2);
    expect(first.div.querySelectorAll("tr.is-muted")).toHaveLength(3);
    expect(chips(first.div)).toEqual(["Tous 6", "LMU 1", "AC EVO 3", "AC Rally 2"]);
    first.unmount();
    const again = render(<SessionsPage />);
    await settle();
    expect(tracks(again.div)).toHaveLength(6);
    again.unmount();
  });

  it("keeps things simple with one game: no game column, no game choice", async () => {
    rows = [row("a", "lmu", "Imola", at(3, 22), 4), row("b", "lmu", "Spa", at(2, 22), 6)];
    const { div, unmount } = render(<SessionsPage />);
    await settle();
    expect(div.querySelector(".sessions-games")).toBeNull();
    expect(div.querySelector(".gametag")).toBeNull();
    expect(div.querySelector(".sessions-empty-switch")).toBeNull();
    expect(div.querySelector(".sessions-sweep")).toBeNull();
    expect(div.querySelectorAll(".sessions-day")).toHaveLength(2);
    unmount();
  });

  it("deletes the sessions without a lap only when the driver confirms", async () => {
    const { div, unmount } = render(<SessionsPage />);
    await settle();
    const open = div.querySelector<HTMLButtonElement>(".sessions-sweep");
    expect(text(open)).toBe("Supprimer les 3 sessions sans tour…");
    act(() => open?.click());
    const dialog = [...div.querySelectorAll<HTMLDialogElement>("dialog")].find((d) => d.open);
    expect(dialog?.getAttribute("aria-label")).toBe("Supprimer les sessions sans tour ?");
    expect(text(dialog)).toContain("C'est définitif");
    expect(deleted).toEqual([]);
    const confirm = dialog?.querySelector<HTMLButtonElement>(".is-danger-solid");
    expect(text(confirm)).toBe("Supprimer 3 session(s)");
    await act(async () => {
      confirm?.click();
    });
    await settle();
    // Those three, and no session with a lap.
    expect(deleted.sort()).toEqual(["e1", "e2", "y2"]);
    expect(dialog?.open).toBe(false);
    expect(text(div.querySelector(".page-subtitle"))).toBe("3 sessions");
    expect(div.querySelector(".sessions-sweep")).toBeNull();
    unmount();
  });

  it("says what could not be deleted", async () => {
    failing = ["e2"];
    const { div, unmount } = render(<SessionsPage />);
    await settle();
    act(() => div.querySelector<HTMLButtonElement>(".sessions-sweep")?.click());
    const dialog = [...div.querySelectorAll<HTMLDialogElement>("dialog")].find((d) => d.open);
    await act(async () => {
      dialog?.querySelector<HTMLButtonElement>(".is-danger-solid")?.click();
    });
    await settle();
    expect(deleted.sort()).toEqual(["e1", "y2"]);
    expect(dialog?.open).toBe(true);
    expect(text(dialog?.querySelector(".form-error"))).toBe(
      "1 session(s) n'ont pas pu être supprimées.",
    );
    unmount();
  });
});
