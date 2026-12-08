/**
 * What a site's `robots.txt` asks of a program like Corde (RFC 9309), asked before its page
 * is read. The phone application reads the schedule pages itself (`mobile/schedule.ts`): it
 * follows the same rules as the server (`crates/corde-server/src/races/robots.rs`), and both
 * are tried against the same examples.
 */

/** The name Corde answers to in a `robots.txt`: the product of its `User-Agent`. */
export const ROBOTS_AGENT = "corde";

/** What asking for `robots.txt` gave. */
export type RobotsAnswer =
  /** The file. */
  | { kind: "rules"; text: string }
  /** The site has none (a 4xx answer): nothing is asked of robots. */
  | { kind: "absent" }
  /** The site could not say: until it can, the page is not read. */
  | { kind: "unreachable"; why: string };

/** The product token of a `User-agent:` value: `Corde/1.0 (+…)` → `corde`. */
function token(value: string): string {
  return (/^[A-Za-z_*-]*/.exec(value)?.[0] ?? "").toLowerCase();
}

/** `pattern` (a path with `*` for anything and a final `$` for the end) matches the start of `path`. */
function matches(pattern: string, path: string): boolean {
  const anchored = pattern.endsWith("$");
  const parts = (anchored ? pattern.slice(0, -1) : pattern).split("*");
  const first = parts.shift() ?? "";
  if (!path.startsWith(first)) return false;
  let rest = path.slice(first.length);
  if (parts.length === 0) return !anchored || rest === "";
  const last = anchored ? parts.pop() : undefined;
  for (const part of parts) {
    const i = rest.indexOf(part);
    if (i < 0) return false;
    rest = rest.slice(i + part.length);
  }
  return last === undefined || rest.endsWith(last);
}

interface Rule {
  allow: boolean;
  pattern: string;
}

/**
 * `true` when `robots` lets the robot named `agent` read `path` (the path and query of the
 * page, starting with `/`). The rules of the groups naming `agent` apply, or those of the `*`
 * groups when none does; the longest rule that matches decides, `Allow` wins a tie; no rule,
 * or no group, lets the page be read.
 */
export function robotsAllows(robots: string, agent: string, path: string): boolean {
  const groups: { agents: string[]; rules: Rule[] }[] = [];
  // A `User-agent` line after rules starts another group; several in a row share one.
  let inRules = true;
  for (const raw of robots.replace(/^﻿/, "").split(/\r?\n/)) {
    const line = (raw.split("#", 1)[0] ?? "").trim();
    const colon = line.indexOf(":");
    if (colon < 0) continue;
    const key = line.slice(0, colon).trim().toLowerCase();
    const value = line.slice(colon + 1).trim();
    if (key === "user-agent") {
      if (inRules) {
        groups.push({ agents: [], rules: [] });
        inRules = false;
      }
      groups[groups.length - 1]?.agents.push(token(value));
    } else if (key === "allow" || key === "disallow") {
      inRules = true;
      // Rules before any group belong to nobody; an empty one forbids nothing.
      if (value !== "")
        groups[groups.length - 1]?.rules.push({ allow: key === "allow", pattern: value });
    }
    // Sitemap, Crawl-delay…: not rules, and they do not end a group.
  }
  const name = agent.toLowerCase();
  const named = (n: string) => groups.filter((g) => g.agents.includes(n));
  const mine = named(name);
  const rules = (mine.length > 0 ? mine : named("*")).flatMap((g) => g.rules);
  let best: { len: number; allow: boolean } | null = null;
  for (const r of rules) {
    if (!matches(r.pattern, path)) continue;
    const len = r.pattern.length;
    if (!best || len > best.len || (len === best.len && r.allow && !best.allow)) {
      best = { len, allow: r.allow };
    }
  }
  return best === null || best.allow;
}

/** `true` when the page at `path` may be read by Corde, given what its site answered. */
export function answerAllows(answer: RobotsAnswer, path: string): boolean {
  if (answer.kind === "rules") return robotsAllows(answer.text, ROBOTS_AGENT, path);
  return answer.kind === "absent";
}

/** The path (and query) of a page on its site: what the rules are about. */
export function pathOf(url: string): string {
  const rest = url.startsWith("https://") ? url.slice("https://".length) : url;
  const slash = rest.indexOf("/");
  return slash < 0 ? "/" : rest.slice(slash);
}
