import type { GameId, SourceStatus, TelemetryFrame } from "@corde/protocol";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { useSettings } from "../store/settings";
import { useTelemetry } from "../store/telemetry";
import { StatusPill } from "./StatusPill";

/** The light of the top bar says which game is detected: Corde reads eight of them. */

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function onTrack(game: GameId) {
  useTelemetry.setState({
    demo: "off",
    socket: "open",
    status: { connected: true, game, in_realtime: true } as SourceStatus,
    frame: { session: { in_realtime: true }, player: {} } as unknown as TelemetryFrame,
  });
}

function pill(): {
  text: string;
  long: string;
  short: string;
  title: string | null;
  done: () => void;
} {
  const div = document.createElement("div");
  document.body.append(div);
  const root = createRoot(div);
  act(() => root.render(<StatusPill onClick={() => {}} />));
  const text = div.querySelector(".status-text");
  return {
    text: text?.textContent ?? "",
    long: div.querySelector(".status-game-long")?.textContent ?? "",
    short: div.querySelector(".status-game-short")?.textContent ?? "",
    title: text?.getAttribute("title") ?? null,
    done: () => {
      act(() => root.unmount());
      div.remove();
    },
  };
}

beforeEach(() => {
  useSettings.setState({ lang: "fr" });
});

afterEach(() => {
  useTelemetry.getState().resetData();
  useTelemetry.setState({ status: null, socket: "idle" });
});

describe("the status light", () => {
  it("names the game on track, in full and in short", () => {
    onTrack("ac_evo");
    const p = pill();
    expect([p.long, p.short, p.title]).toEqual(["Assetto Corsa EVO", "AC EVO", "Jeu détecté"]);
    p.done();
    onTrack("lmu");
    const q = pill();
    expect([q.long, q.short]).toEqual(["Le Mans Ultimate", "LMU"]);
    q.done();
  });

  it("keeps its plain words when the game has no name, or is not on track", () => {
    onTrack("sim");
    const p = pill();
    expect([p.text, p.long]).toEqual(["Jeu détecté", ""]);
    p.done();
    useTelemetry.setState({
      socket: "open",
      status: { connected: false, game: "unknown" } as SourceStatus,
      frame: null,
    });
    const q = pill();
    expect(q.long).toBe("");
    expect(q.text).not.toBe("");
    q.done();
  });
});
