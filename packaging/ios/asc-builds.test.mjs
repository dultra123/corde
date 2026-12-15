// node --test packaging/ios/asc-builds.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { rowsFrom, stateOf, table, usageFrom, utc, verdict } from "./asc-builds.mjs";

const build = (id, number, version, processing, internal, extra = {}) => ({
  data: {
    type: "builds",
    id,
    attributes: { version: number, uploadedDate: "2026-12-15T05:47:44-08:00", processingState: processing, expired: false, minOsVersion: "17.0", ...extra },
    relationships: {
      preReleaseVersion: { data: { type: "preReleaseVersions", id: `v-${version}` } },
      buildBetaDetail: { data: { type: "buildBetaDetails", id } },
    },
  },
  included: [
    { type: "preReleaseVersions", id: `v-${version}`, attributes: { version } },
    { type: "buildBetaDetails", id, attributes: { internalBuildState: internal, externalBuildState: "READY_FOR_BETA_SUBMISSION" } },
  ],
});

const response = (...builds) => ({
  data: builds.map((b) => b.data),
  included: builds.flatMap((b) => b.included),
});

test("a build is read with its version, number and both states", () => {
  const rows = rowsFrom(response(build("b51", "51", "1.16.1", "VALID", "IN_BETA_TESTING")));
  assert.deepEqual(rows, [
    {
      id: "b51",
      version: "1.16.1",
      build: "51",
      uploaded: "2026-12-15T05:47:44-08:00",
      processing: "VALID",
      expired: false,
      minOs: "17.0",
      internal: "IN_BETA_TESTING",
      external: "READY_FOR_BETA_SUBMISSION",
    },
  ]);
  assert.equal(stateOf(rows[0]), "proposé aux testeurs");
  assert.match(table(rows)[2], /^\| 1\.16\.1 \| 51 \| 2026-12-15 13:47 \| VALID \| IN_BETA_TESTING \| 17\.0 \| \? \| \? \|$/);
  rows[0].usage = { installs: 1, sessions: 4 };
  assert.match(table(rows)[2], /\| 1 \| 4 \|$/);
});

test("Apple's local time stamp is given in UTC", () => {
  assert.equal(utc("2026-12-14T21:57:44-08:00"), "2026-12-15 05:57");
  assert.equal(utc(null), "?");
  assert.equal(utc("pas une date"), "?");
});

test("installs and sessions of a build are summed, and an odd answer is not guessed", () => {
  const answer = {
    data: [
      {
        dataPoints: [
          { start: "2026-12-10", end: "2026-12-11", values: { installCount: 1, sessionCount: 3, crashCount: 0 } },
          { start: "2026-12-11", end: "2026-12-12", values: { installCount: 0, sessionCount: 2 } },
        ],
      },
    ],
  };
  assert.deepEqual(usageFrom(answer), { installs: 1, sessions: 5 });
  assert.deepEqual(usageFrom({ data: [] }), { installs: 0, sessions: 0 });
  assert.equal(usageFrom({}), null);
  assert.equal(usageFrom(null), null);
});

test("an empty or odd answer gives no row and says so", () => {
  assert.deepEqual(rowsFrom(null), []);
  assert.deepEqual(rowsFrom({ data: [] }), []);
  assert.match(verdict([], [], "1.16.1")[0], /aucun build/);
});

test("states are told apart", () => {
  const row = (processing, internal, expired = false) => ({ processing, internal, expired });
  assert.equal(stateOf(row("PROCESSING", "PROCESSING")), "en cours de traitement chez Apple");
  assert.equal(stateOf(row("INVALID", "?")), "refusé par Apple après l'envoi");
  assert.equal(stateOf(row("VALID", "MISSING_EXPORT_COMPLIANCE")), "bloqué : question sur le chiffrement sans réponse");
  assert.equal(stateOf(row("VALID", "READY_FOR_BETA_TESTING")), "prêt, mais donné à aucun groupe de testeurs");
  assert.equal(stateOf(row("VALID", "IN_BETA_TESTING", true)), "expiré");
  assert.equal(stateOf(row("VALID", "SOMETHING_NEW")), "SOMETHING_NEW");
});

test("the expected version missing from Apple's list is said plainly", () => {
  const rows = rowsFrom(response(build("b49", "49", "1.15.0", "VALID", "IN_BETA_TESTING")));
  const lines = verdict(rows, [{ internal: true, allBuilds: true, testers: 1, hasNewest: true }], "1.16.1");
  assert.equal(lines.length, 1);
  assert.match(lines[0], /Aucun build de la version 1\.16\.1/);
  assert.match(lines[0], /1\.15\.0 \(49\)/);
});

test("a build ready but given to no group is explained", () => {
  const rows = rowsFrom(response(build("b51", "51", "1.16.1", "VALID", "READY_FOR_BETA_TESTING")));
  const lines = verdict(rows, [{ internal: true, allBuilds: false, testers: 1, hasNewest: false }], "1.16.1");
  assert.match(lines[0], /Build 1\.16\.1 \(51\) : prêt, mais donné à aucun groupe/);
  assert.match(lines[1], /1 testeur\(s\), ne reçoit PAS les builds automatiquement, N'A PAS ce build/);
  assert.match(lines[2], /ajouter au groupe/);
});

test("a build offered to testers points at the phone, and no group is said too", () => {
  const rows = rowsFrom(response(build("b51", "51", "1.16.1", "VALID", "IN_BETA_TESTING")));
  const ok = verdict(rows, [{ internal: true, allBuilds: true, testers: 2, hasNewest: true }], null);
  assert.match(ok[1], /2 testeur\(s\), reçoit tous les builds automatiquement, a ce build/);
  assert.match(ok[2], /TestFlight/);
  const none = verdict(rows, [{ internal: false, allBuilds: false, testers: 0, hasNewest: false }], null);
  assert.match(none[1], /Aucun groupe de testeurs internes/);
});

test("what could not be read is not guessed", () => {
  const rows = rowsFrom(response(build("b51", "51", "1.16.1", "VALID", "IN_BETA_TESTING")));
  const lines = verdict(rows, [{ internal: true, allBuilds: true, testers: null, hasNewest: null }], null);
  assert.match(lines[1], /testeurs non lus/);
  assert.match(lines[1], /accès au build non lu/);
});
