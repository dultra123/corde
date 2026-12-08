import { describe, expect, it } from "vitest";
import { answerAllows, pathOf, ROBOTS_AGENT, robotsAllows } from "./robots";

/**
 * The same examples as the server's (`crates/corde-server/src/races/robots.rs`, `EXAMPLES`),
 * in the same order: `[robots.txt, path, allowed]`. A change there is a change here.
 */
const EXAMPLES: [string, string, boolean][] = [
  ["", "/", true],
  ["Sitemap: https://example.org/sitemap.xml\n", "/schedule", true],
  ["User-agent: *\nDisallow:\n", "/", true],
  ["User-agent: *\nDisallow: /\n", "/", false],
  ["User-agent: *\nDisallow: /\n", "/schedule", false],
  ["user-agent:*\ndisallow:/\n", "/", false],
  ["User-agent: * # everyone\nDisallow: / # all of it\n", "/schedule", false],
  ["User-agent: GPTBot\nDisallow: /\n", "/", true],
  [
    "User-agent: GPTBot\nUser-agent: ClaudeBot\nDisallow: /\n\nUser-agent: *\nDisallow: /admin\n",
    "/schedule",
    true,
  ],
  ["User-agent: *\nDisallow: /\n\nUser-agent: Corde\nAllow: /\n", "/", true],
  ["User-agent: *\nAllow: /\n\nUser-agent: corde\nDisallow: /\n", "/", false],
  ["User-agent: Corde/1.0\nDisallow: /schedule\n", "/schedule", false],
  ["User-agent: Corde\nDisallow: /private\n\nUser-agent: *\nDisallow: /\n", "/", true],
  ["User-agent: *\nDisallow: /a\n\nUser-agent: *\nDisallow: /schedule\n", "/schedule", false],
  ["User-agent: *\nDisallow: /\nAllow: /schedule\n", "/schedule", true],
  ["User-agent: *\nDisallow: /\nAllow: /schedule\n", "/", false],
  ["User-agent: *\nAllow: /\nDisallow: /schedule\n", "/schedule", false],
  ["User-agent: *\nDisallow: /schedule\nAllow: /schedule\n", "/schedule", true],
  ["User-agent: *\nDisallow: /sched\n", "/schedule", false],
  ["User-agent: *\nDisallow: /schedule/\n", "/schedule", true],
  ["User-agent: *\nDisallow: /events\n", "/", true],
  ["User-agent: *\nDisallow: /*?\n", "/", true],
  ["User-agent: *\nDisallow: /*?\n", "/?week=2", false],
  ["User-agent: *\nDisallow: /$\n", "/", false],
  ["User-agent: *\nDisallow: /$\n", "/schedule", true],
  ["User-agent: *\nDisallow: /*.json$\n", "/data/races.json", false],
  ["User-agent: *\nDisallow: /*.json$\n", "/data/races.json5", true],
  ["User-agent: *\nDisallow: *\n", "/schedule", false],
  ["User-agent: *\nDisallow: /a*c*e\n", "/abcde/f", false],
  ["User-agent: *\nDisallow: /a*c*e$\n", "/abcde/f", true],
  ["User-agent: *\nDisallow: /a*c*f$\n", "/abcde/f", false],
  ["User-agent: *\nDisallow: /a*c*e$\n", "/abcde", false],
  ["Disallow: /\n", "/", true],
  ["User-agent: *\r\nCrawl-delay: 10\r\nDisallow: /\r\n", "/", false],
  ["User-agent: *\nSitemap: https://example.org/s.xml\nDisallow: /\n", "/", false],
  ["\uFEFFUser-agent: *\nDisallow: /\n", "/", false],
];

describe("a site's robots.txt", () => {
  it("is followed, as on the server", () => {
    expect(EXAMPLES).toHaveLength(36);
    EXAMPLES.forEach(([robots, path, allowed], i) => {
      expect(
        robotsAllows(robots, ROBOTS_AGENT, path),
        `example ${i}: ${JSON.stringify(robots)} for ${path}`,
      ).toBe(allowed);
    });
  });

  it("leaves a page unread when its site cannot say", () => {
    expect(answerAllows({ kind: "absent" }, "/")).toBe(true);
    expect(answerAllows({ kind: "unreachable", why: "503" }, "/")).toBe(false);
    expect(answerAllows({ kind: "rules", text: "User-agent: *\nDisallow: /x\n" }, "/")).toBe(true);
    expect(answerAllows({ kind: "rules", text: "User-agent: *\nDisallow: /\n" }, "/")).toBe(false);
  });

  it("is only text, whatever it holds", () => {
    expect(
      robotsAllows("User-agent: *\nDisallow: /nothing\n".repeat(20_000), ROBOTS_AGENT, "/"),
    ).toBe(true);
    expect(robotsAllows("<html>not a robots file</html>", ROBOTS_AGENT, "/")).toBe(true);
    expect(robotsAllows("Disallow /\nUser-agent *\n::::\n", ROBOTS_AGENT, "/")).toBe(true);
    expect(robotsAllows("User-agent: *\nDisallow: /é*è\n", ROBOTS_AGENT, "/élève")).toBe(false);
    // Names that are not a robot's: `constructor` is no group.
    expect(robotsAllows("User-agent: constructor\nDisallow: /\n", "constructor", "/")).toBe(false);
    expect(robotsAllows("User-agent: *\nDisallow: /\n", "__proto__", "/")).toBe(false);
  });

  it("is asked about the path of the page", () => {
    expect(pathOf("https://racecontrol.gg/")).toBe("/");
    expect(pathOf("https://lmu.tools/schedule")).toBe("/schedule");
    expect(pathOf("https://lmu.tools/schedule?week=2")).toBe("/schedule?week=2");
    expect(pathOf("https://lmu.tools")).toBe("/");
  });
});
