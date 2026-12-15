import { describe, expect, it } from "vitest";
import {
  DAILY,
  lmuToolsPage,
  type Markup,
  WEEKLY_OVER,
  WEEKLY_RUNNING,
} from "./fixtures/lmutools-page";
import { buildSchedule } from "./model";
import { classTags, parseLmuTools, viewRaces } from "./parse";

/** Tuesday 15 December 2026, 05:12 UTC: when the page was read. */
const NOW = Date.UTC(2026, 11, 15, 5, 12);
const MARKUPS: Markup[] = ["plain", "inline", "glued", "markers"];
const at = (d: number, h: number, mi: number) => Date.UTC(2026, 11, d, h, mi);

describe("lmu.tools as it read on 15 December 2026", () => {
  for (const m of MARKUPS) {
    describe(`mark-up « ${m} »`, () => {
      const lt = parseLmuTools(lmuToolsPage(m), NOW);

      it("reads every daily race, with its three starts", () => {
        expect(lt.daily.map((r) => r.name)).toEqual(DAILY.map((c) => c.name));
        expect(lt.daily.map((r) => r.track)).toEqual(DAILY.map((c) => c.track));
        expect(lt.daily[0]?.starts).toEqual([at(15, 5, 50), at(15, 6, 50), at(15, 7, 50)]);
        expect(lt.daily[1]?.starts).toEqual([at(15, 6, 10), at(15, 7, 10), at(15, 8, 10)]);
        expect(lt.daily[2]?.starts).toEqual([at(15, 6, 30), at(15, 7, 30), at(15, 8, 30)]);
        expect(lt.offset).toBe(0);
      });

      it("reads classes, format, multipliers and set-up", () => {
        expect(lt.daily[0]?.classes).toEqual(["LMP2", "LMP3", "LMGT3"]);
        expect(lt.daily[1]?.classes).toEqual([]);
        expect(lt.daily[0]?.fmt).toEqual({ p: 2, q: 10, r: 30 });
        expect(lt.daily[0]).toMatchObject({ srMult: 1.5, drMult: 2, setup: "open" });
        expect(lt.daily[2]).toMatchObject({ srMult: 1.2, drMult: 1.2, setup: "fixed" });
        expect(lt.daily.map((r) => r.level)).toEqual(["advanced", "beginner", "intermediate"]);
      });

      it("keeps the weekly races whose week is over, without a start", () => {
        expect(lt.weekly.map((r) => r.name)).toEqual(WEEKLY_OVER.map((c) => c.name));
        expect(lt.weekly.every((r) => r.starts.length === 0)).toBe(true);
        expect(lt.weekly[0]?.classes).toEqual(["HYPERCAR", "LMP2", "LMGT3"]);
        expect(lt.over).toEqual({ weekly: 2, daily: 0, champ: 0 });
        expect(lt.missed).toBe(0);
      });

      it("reads the special event", () => {
        expect(lt.special).toHaveLength(1);
        expect(lt.special[0]).toMatchObject({
          name: "6h Watkins Glen",
          track: "Watkins Glen",
          hours: 6,
          classes: ["HYPERCAR", "LMP2", "LMGT3"],
        });
      });

      it("gives the page something to show when it is the only source", () => {
        const view = buildSchedule({
          enabled: true,
          sources: [
            {
              id: "racecontrol",
              url: "https://racecontrol.gg/",
              state: "ok",
              fetched_at_ms: NOW,
              attempted_at_ms: NOW,
              error: null,
              html: "<html><body><div id='app'></div></body></html>",
            },
            {
              id: "lmutools",
              url: "https://lmu.tools/schedule",
              state: "ok",
              fetched_at_ms: NOW,
              attempted_at_ms: NOW,
              error: null,
              html: lmuToolsPage(m),
            },
          ],
        });
        expect(view.sources.map((s) => s.unreadable)).toEqual([true, false]);
        expect(view.sources[1]).toMatchObject({ count: 6, partial: false });
        const shown = viewRaces(view.schedule?.races || [], 0, NOW);
        expect(shown.filter((r) => r.cat === "daily")).toHaveLength(3);
        expect(shown.filter((r) => r.cat === "weekly")).toHaveLength(0);
        expect(shown.filter((r) => r.cat === "special")).toHaveLength(1);
        expect(view.schedule?.over).toEqual({ weekly: 2, daily: 0, champ: 0 });
      });
    });
  }

  it("reads the weekly races while their week is running", () => {
    const sunday = Date.UTC(2026, 11, 13, 21, 16);
    for (const m of MARKUPS) {
      const lt = parseLmuTools(lmuToolsPage(m, { weekly: WEEKLY_RUNNING, daily: [] }), sunday);
      expect(lt.weekly).toHaveLength(1);
      expect(lt.weekly[0]?.starts).toEqual([at(13, 22, 0), at(14, 1, 0), at(14, 4, 0)]);
      expect(lt.over.weekly).toBe(0);
    }
  });

  it("says so when the race cards are there but their times cannot be read", () => {
    const odd = lmuToolsPage("plain").replace(/(Mon|Tue|Wed|Thu|Fri|Sat|Sun) (\d\d:\d\d)/g, "$2");
    const lt = parseLmuTools(odd, NOW);
    expect(lt.daily).toHaveLength(0);
    expect(lt.missed).toBe(3);
    expect(lt.special).toHaveLength(1);
    const view = buildSchedule({
      enabled: true,
      sources: [
        {
          id: "lmutools",
          url: "https://lmu.tools/schedule",
          state: "ok",
          fetched_at_ms: NOW,
          attempted_at_ms: NOW,
          error: null,
          html: odd,
        },
      ],
    });
    expect(view.sources[0]).toMatchObject({ unreadable: true, partial: true, count: 3 });
    expect(view.schedule?.races.filter((r) => r.cat === "special")).toHaveLength(1);
  });

  it("does not take the minutes of a session for a countdown", () => {
    const lt = parseLmuTools(lmuToolsPage("plain"), NOW);
    expect(lt.daily[0]?.fmt?.r).toBe(30);
    expect(lt.daily[0]?.starts[0]).toBe(at(15, 5, 50));
  });
});

describe("class tags", () => {
  it("are found when written apart or stuck together", () => {
    expect(classTags(["HYP", "LMP2", "GT3"])).toEqual(["HYPERCAR", "LMP2", "LMGT3"]);
    expect(classTags(["HYPLMP2GT3"])).toEqual(["HYPERCAR", "LMP2", "LMGT3"]);
    expect(classTags(["HypercarWEC LMP2LMGT3"])).toEqual(["HYPERCAR", "LMP2", "LMGT3"]);
    expect(classTags(["LMP2 (ELMS)LMP3GT3"])).toEqual(["LMP2", "LMP3", "LMGT3"]);
    expect(classTags(["Hypercars", "LMGTE"])).toEqual(["HYPERCAR", "LMGTE"]);
  });
});
