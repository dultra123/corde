/**
 * The schedule page of lmu.tools as it read on 15 December 2026, rebuilt for the tests.
 *
 * The words, their order, the headings and the link addresses are those of the page that day; the
 * tags around them are NOT known (the page could only be read as text), so the same content is
 * built in several plausible mark-ups and the reader has to understand every one of them.
 */

export interface PageCard {
  name: string;
  track: string;
  classes: string[];
  p: number;
  q: number;
  r: number;
  settings: string;
  /** `Tue 05:50 in 38m`, cut as `["Tue", "05:50", "in 38m"]`; absent when the races are over. */
  next?: [string, string, string];
  /** `then Tue 06:50 · Tue 07:50`, as `[["Tue", "06:50"], ["Tue", "07:50"]]`. */
  later?: [string, string][];
  /** `Ran every 180 min`: what the page writes once a week's races are over. */
  ran?: string;
  fuel: string;
}

export type Markup = "plain" | "inline" | "glued" | "markers";

export const WEEKLY_OVER: PageCard[] = [
  {
    name: "2.4h Watkins Glen",
    track: "Watkins Glen (GP)",
    classes: ["HYP", "LMP2", "GT3"],
    p: 5,
    q: 10,
    r: 144,
    settings: "Split 62 · SR 3.0x / DR 3.0x · open setup · realistic damage",
    ran: "Ran every 180 min",
    fuel: "https://www.lmu.tools/fuel-calculator?h=2&m=24",
  },
  {
    name: "2.4h Le Mans",
    track: "Le Mans (WEC)",
    classes: ["HYP", "LMP2"],
    p: 5,
    q: 10,
    r: 144,
    settings: "Split 62 · SR 3.0x / DR 3.0x · open setup · realistic damage",
    ran: "Ran every 180 min",
    fuel: "https://www.lmu.tools/fuel-calculator?h=2&m=24",
  },
];

/** The same weekly races while their week is running (Sunday 13 December, 21:16 UTC). */
export const WEEKLY_RUNNING: PageCard[] = [
  {
    ...(WEEKLY_OVER[0] as PageCard),
    ran: undefined,
    next: ["Sun", "22:00", "in 44m"],
    later: [
      ["Mon", "01:00"],
      ["Mon", "04:00"],
    ],
  },
];

export const DAILY: PageCard[] = [
  {
    name: "ELMS Sprint Trophy",
    track: "Indianapolis (RC)",
    classes: ["LMP2 (ELMS)", "LMP3", "GT3"],
    p: 2,
    q: 10,
    r: 30,
    settings: "Split 45 · SR 1.5x / DR 2.0x · open setup · realistic damage",
    next: ["Tue", "05:50", "in 38m"],
    later: [
      ["Tue", "06:50"],
      ["Tue", "07:50"],
    ],
    fuel: "https://www.lmu.tools/fuel-calculator?h=0&m=30",
  },
  {
    name: "Garage 56 Sprint",
    track: "Watkins Glen (Short)",
    classes: [],
    p: 3,
    q: 8,
    r: 30,
    settings: "Split 45 · SR 1.0x / DR 1.0x · open setup · realistic damage",
    next: ["Tue", "06:10", "in 58m"],
    later: [
      ["Tue", "07:10"],
      ["Tue", "08:10"],
    ],
    fuel: "https://www.lmu.tools/fuel-calculator?h=0&m=30",
  },
  {
    name: "LMGT3 Fixed",
    track: "Watkins Glen (GP)",
    classes: ["GT3"],
    p: 3,
    q: 8,
    r: 25,
    settings: "Split 45 · SR 1.2x / DR 1.2x · fixed setup · realistic damage",
    next: ["Tue", "06:30", "in 1h 18m"],
    later: [
      ["Tue", "07:30"],
      ["Tue", "08:30"],
    ],
    fuel: "https://www.lmu.tools/fuel-calculator?h=0&m=25",
  },
];

function card(c: PageCard, m: Markup): string {
  const classes =
    m === "glued"
      ? `<div>${c.classes.join("")}</div>`
      : `<div>${c.classes.map((k) => `<span>${k}</span>`).join("")}</div>`;
  const sep = m === "markers" ? "<!--!-->" : "";
  let times = "";
  if (c.next) {
    const [d, h, inn] = c.next;
    const later = c.later || [];
    if (m === "inline") {
      times = `<p><span>${d}</span> <strong>${h}</strong> <span>${inn}</span></p><p>then ${later
        .map(([a, b]) => `<span>${a}</span> <strong>${b}</strong>`)
        .join(" · ")}</p>`;
    } else {
      times = `<p>${d} ${sep}${h}${sep} ${inn}</p><p>then ${later
        .map(([a, b]) => `${a} ${sep}${b}`)
        .join(" · ")}</p>`;
    }
  }
  const ran = c.ran ? `<p>${c.ran}</p>` : "";
  const link =
    m === "inline"
      ? `<a href="${c.fuel.replace(/&/g, "&amp;")}">Fuel calculator <span>→</span></a>`
      : `<a href="${c.fuel.replace(/&/g, "&amp;")}">Fuel calculator →</a>`;
  return `<article><h4>${c.name}</h4><p>${c.track}</p>${c.classes.length ? classes : ""}
<dl><dt>Practice</dt><dd>${c.p} min</dd><dt>Qualifying</dt><dd>${c.q} min</dd><dt>Race</dt><dd>${c.r} min</dd></dl>
<p>${c.settings}</p>${times}${ran}${link}</article>`;
}

export interface PageOptions {
  weekly?: PageCard[];
  daily?: PageCard[];
  special?: boolean;
}

/** The whole page, in one of the mark-ups. */
export function lmuToolsPage(m: Markup, o: PageOptions = {}): string {
  const weekly = o.weekly || WEEKLY_OVER;
  const daily = o.daily || DAILY;
  const special =
    o.special === false
      ? ""
      : `<h3>December 2026</h3>
<article><span>6 hrs</span><span>Next up</span><h4>Watkins Glen</h4><p>Fri 18 – Sun 20 Dec</p>
<div><span>Hypercar</span><span>WEC LMP2</span><span>LMGT3</span></div>
<a href="/stint-planner/event/new?minutes=360" title="Plan this race in the stint planner"></a>
<a href="/poll/new?title=6h%20Watkins%20Glen&amp;from=2026-12-18&amp;to=2026-12-20&amp;dayStart=0&amp;dayEnd=24" title="Create availability poll"></a>
</article>
<button>View past events (2)</button>
<p><a href="https://lemansultimate.com/special-events-calendar-q3-4-2026/">Source: official Special Events calendar</a> · Updated 15 Dec 01:35</p>`;
  return `<!DOCTYPE html><html><head><title>LMU Race Schedule – Online Races &amp; Special Events for Le Mans Ultimate</title>
<style>.x{color:red}</style></head><body>
<nav><a href="/schedule">Schedule</a><a href="/availability">Availability</a><a href="/fuel-calculator">Fuel Calculator</a><a href="/login">Login</a><a href="/register">Register</a></nav>
<main><h1>LMU Race Schedule</h1>
<p>Special events and online races for Le Mans Ultimate — times shown in UTC.</p>
<div role="tablist"><button>Special Events</button><button>Online Races</button></div>
<section><h2>Special Events</h2>${special}</section>
<section><h2>Online Races</h2>
<h3>Weekly Races</h3>${weekly.map((c) => card(c, m)).join("\n")}
<h3>Daily Races</h3>${daily.map((c) => card(c, m)).join("\n")}
<p>Updated 15 Dec 05:06</p></section></main>
<footer><p>© 2026 lmu.tools</p><a href="/fuel-calculator">Fuel Calculator</a><a href="/feedback">Feedback</a></footer>
<div id="blazor-error-ui">An unhandled error has occurred.</div>
</body></html>`;
}
