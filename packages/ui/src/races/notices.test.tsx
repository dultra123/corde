import { act, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, describe, expect, it } from "vitest";
import { useSettings } from "../store/settings";
import type { SourceView } from "./model";
import { MyRaces, REGISTER_URL, SourceNotice } from "./RacesPage";

/**
 * What the « Courses » page says about a source it does not read, and where it sends the
 * driver to sign up: the site, in the driver's own browser — never Corde in the driver's name.
 */

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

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

const source = (over: Partial<SourceView>): SourceView => ({
  id: "racecontrol",
  url: "https://racecontrol.gg/",
  state: "ok",
  fetchedAt: 1,
  error: null,
  unreadable: false,
  partial: false,
  count: 3,
  ...over,
});

beforeEach(() => {
  useSettings.setState({ lang: "fr" });
});

describe("a source", () => {
  it("says nothing when it was read", () => {
    const { div, unmount } = render(<SourceNotice s={source({})} />);
    expect(div.textContent).toBe("");
    unmount();
  });

  it("says that its site does not want robots, and offers the site itself", () => {
    const { div, unmount } = render(
      <SourceNotice s={source({ state: "refused", fetchedAt: null, count: 0, error: "robots" })} />,
    );
    expect(div.querySelector(".races-notice-title")?.textContent).toBe(
      "racecontrol.gg demande aux programmes de ne pas lire sa page",
    );
    expect(div.textContent).toContain(
      "Corde respecte cette consigne (le fichier robots.txt du site)",
    );
    const link = div.querySelector<HTMLAnchorElement>("a.link");
    expect(link?.getAttribute("href")).toBe("https://racecontrol.gg/");
    expect(link?.target).toBe("_blank");
    expect(link?.rel).toBe("noreferrer noopener");
    unmount();
  });

  it("says when a page could not be used, and that it is left alone for a while", () => {
    const { div, unmount } = render(<SourceNotice s={source({ unreadable: true, count: 0 })} />);
    expect(div.textContent).toContain("La page de racecontrol.gg n'a pas pu être lue");
    expect(div.textContent).toContain("toutes les 6 heures");
    unmount();
  });

  it("says why the RaceControl page is not read any more, and where the schedule comes from", () => {
    const { div, unmount } = render(<SourceNotice s={source({ unreadable: true, count: 0 })} />);
    expect(div.textContent).toContain("RaceControl a un nouveau site depuis la mise à jour 1.5");
    expect(div.textContent).toContain("le planning affiché vient de lmu.tools, sans les images");
    expect(div.textContent).toContain("diagnostics/races/racecontrol.html");
    unmount();
  });

  it("says so when the races of a page are there but not their times", () => {
    const lt = source({
      id: "lmutools",
      url: "https://lmu.tools/schedule",
      unreadable: true,
      partial: true,
      count: 3,
    });
    const { div, unmount } = render(<SourceNotice s={lt} />);
    expect(div.textContent).toContain("La page de lmu.tools n'a pas pu être lue");
    expect(div.textContent).toContain("Corde n'a pas compris leurs horaires");
    expect(div.textContent).toContain("diagnostics/races/lmutools.html");
    unmount();
  });

  it("keeps the plain explanation for a page where nothing was recognised", () => {
    const lt = source({
      id: "lmutools",
      url: "https://lmu.tools/schedule",
      unreadable: true,
      count: 0,
    });
    const { div, unmount } = render(<SourceNotice s={lt} />);
    expect(div.textContent).toContain("Aucune course n'y a été reconnue");
    unmount();
  });
});

describe("signing up", () => {
  it("is a link to the site, opened by the driver's browser", () => {
    const { div, unmount } = render(
      <MyRaces
        picks={[]}
        now={Date.UTC(2026, 11, 8)}
        settings={null}
        onRemove={() => {}}
        busy={null}
      />,
    );
    const link = div.querySelector<HTMLAnchorElement>(".races-register a");
    expect(link?.textContent).toBe("S'inscrire sur RaceControl.gg ↗");
    expect(link?.getAttribute("href")).toBe(REGISTER_URL);
    expect(REGISTER_URL).toBe("https://www.racecontrol.gg/");
    expect(link?.target).toBe("_blank");
    expect(link?.rel).toBe("noreferrer noopener");
    // Said plainly: Corde does not sign up for the driver.
    expect(div.querySelector(".races-register")?.textContent).toContain(
      "elle ne s'inscrit pas à ta place",
    );
    unmount();
  });
});
