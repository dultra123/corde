#!/usr/bin/env node
// Où en sont, chez Apple, les derniers builds envoyés vers TestFlight ? Lecture seule.
//
//   ASC_KEY_PATH=…/AuthKey_XXXX.p8 ASC_KEY_ID=… ASC_ISSUER_ID=… \
//     node packaging/ios/asc-builds.mjs --bundle-id io.github.dultra123.corde [--expect 1.16.1]
//
// « Upload succeeded » à la fin du workflow iOS dit seulement qu'Apple a reçu le fichier. Ensuite
// Apple le traite, puis TestFlight le propose (ou non) aux testeurs : ce script lit ces deux états
// pour les derniers builds, et les groupes de testeurs, avec la clé d'API déjà utilisée pour signer.
//
// Le journal d'un dépôt public est public : le script ne demande à Apple NI nom, NI adresse
// e-mail de testeur, NI nom de groupe (les champs ne sont pas dans la requête), et n'affiche que
// des versions, des numéros de build, des dates, des états et des comptes.
//
// Il vit hors de apps/mobile/ exprès : y toucher relancerait un envoi vers TestFlight.

import { appendFileSync, readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { client } from "../../apps/mobile/scripts/asc-api.mjs";

const BUILD_FIELDS =
  "fields[builds]=version,uploadedDate,processingState,expired,expirationDate,minOsVersion,preReleaseVersion,buildBetaDetail" +
  "&fields[preReleaseVersions]=version" +
  "&fields[buildBetaDetails]=internalBuildState,externalBuildState,autoNotifyEnabled";

/** Une ligne par build, du plus récent au plus ancien, à partir de la réponse de `/v1/builds`. */
export function rowsFrom(response) {
  const included = new Map((response?.included ?? []).map((i) => [`${i.type}/${i.id}`, i]));
  const related = (build, name) => {
    const ref = build.relationships?.[name]?.data;
    return ref ? (included.get(`${ref.type}/${ref.id}`)?.attributes ?? null) : null;
  };
  return (response?.data ?? []).map((build) => {
    const a = build.attributes ?? {};
    const beta = related(build, "buildBetaDetail");
    return {
      id: build.id,
      version: related(build, "preReleaseVersion")?.version ?? "?",
      build: String(a.version ?? "?"),
      uploaded: a.uploadedDate ?? null,
      processing: a.processingState ?? "?",
      expired: a.expired === true,
      minOs: a.minOsVersion ?? null,
      internal: beta?.internalBuildState ?? "?",
      external: beta?.externalBuildState ?? "?",
    };
  });
}

const PROCESSING = {
  PROCESSING: "en cours de traitement chez Apple",
  FAILED: "traitement échoué chez Apple",
  INVALID: "refusé par Apple après l'envoi",
  VALID: "traité",
};

const INTERNAL = {
  PROCESSING: "en cours de traitement",
  PROCESSING_EXCEPTION: "traitement en erreur",
  MISSING_EXPORT_COMPLIANCE: "bloqué : question sur le chiffrement sans réponse",
  READY_FOR_BETA_TESTING: "prêt, mais donné à aucun groupe de testeurs",
  IN_BETA_TESTING: "proposé aux testeurs",
  EXPIRED: "expiré",
  IN_EXPORT_COMPLIANCE_REVIEW: "en examen (chiffrement)",
};

/** L'état d'un build en une phrase. */
export function stateOf(row) {
  if (row.expired) return "expiré";
  if (row.processing !== "VALID") return PROCESSING[row.processing] ?? row.processing;
  return INTERNAL[row.internal] ?? row.internal;
}

/**
 * Ce qu'il faut comprendre, en clair : le build attendu est-il arrivé, et qu'est-ce qui le retient ?
 * `groups` : `{ internal, allBuilds, testers, hasNewest }` par groupe (voir `main`).
 */
export function verdict(rows, groups, expect) {
  const lines = [];
  const newest = rows[0];
  if (!newest) {
    return ["Apple ne liste aucun build pour cette application : rien n'a été accepté."];
  }
  const wanted = expect ? rows.find((r) => r.version === expect) : newest;
  if (expect && !wanted) {
    lines.push(
      `Aucun build de la version ${expect} chez Apple (le plus récent est ${newest.version} (${newest.build})). ` +
        "Un fichier envoyé puis refusé au traitement n'apparaît pas dans cette liste : Apple l'explique alors par e-mail au titulaire du compte.",
    );
    return lines;
  }
  const row = wanted ?? newest;
  lines.push(`Build ${row.version} (${row.build}) : ${stateOf(row)}.`);
  const internal = groups.filter((g) => g.internal);
  if (!internal.length) {
    lines.push("Aucun groupe de testeurs internes : personne ne reçoit les builds.");
    return lines;
  }
  for (const [i, g] of internal.entries()) {
    const who = `Groupe interne ${i + 1}`;
    const testers = g.testers === null ? "testeurs non lus" : `${g.testers} testeur(s)`;
    const has =
      g.hasNewest === null ? "accès au build non lu" : g.hasNewest ? "a ce build" : "N'A PAS ce build";
    lines.push(
      `${who} : ${testers}, ${g.allBuilds ? "reçoit tous les builds automatiquement" : "ne reçoit PAS les builds automatiquement"}, ${has}.`,
    );
  }
  if (row.processing === "VALID" && row.internal === "IN_BETA_TESTING") {
    lines.push(
      "Côté Apple, le build est proposé aux testeurs : s'il n'apparaît pas sur l'iPhone, c'est du côté de l'application TestFlight (compte, liste à rafraîchir).",
    );
  } else if (row.processing === "VALID" && row.internal === "READY_FOR_BETA_TESTING") {
    lines.push(
      "Le build est prêt mais aucun groupe ne l'a : il faut l'ajouter au groupe dans App Store Connect, ou activer la distribution automatique du groupe.",
    );
  }
  return lines;
}

/** Apple date ses envois dans son propre fuseau (« …-08:00 ») : l'heure est rendue en UTC. */
export function utc(stamp) {
  const at = stamp ? new Date(stamp) : null;
  return at && !Number.isNaN(at.getTime()) ? at.toISOString().replace("T", " ").slice(0, 16) : "?";
}

/**
 * Installations et ouvertures d'un build, d'après `/v1/builds/{id}/metrics/betaBuildUsages` :
 * des comptes, jamais des personnes. `null` si la réponse n'a pas la forme attendue.
 */
export function usageFrom(response) {
  const points = (response?.data ?? []).flatMap((d) => d?.dataPoints ?? []);
  if (!Array.isArray(response?.data)) return null;
  let installs = 0;
  let sessions = 0;
  for (const p of points) {
    installs += Number(p?.values?.installCount ?? 0);
    sessions += Number(p?.values?.sessionCount ?? 0);
  }
  return { installs, sessions };
}

/** Tableau Markdown des builds. */
export function table(rows) {
  const out = [
    "| Version | Build | Envoyé (UTC) | Traitement | TestFlight interne | iOS minimum | Installations | Ouvertures |",
    "|---|---|---|---|---|---|---|---|",
  ];
  for (const r of rows) {
    const u = r.usage ?? null;
    out.push(
      `| ${r.version} | ${r.build} | ${utc(r.uploaded)} | ${r.processing} | ${r.expired ? "EXPIRED" : r.internal} | ${r.minOs ?? "?"} | ${u ? u.installs : "?"} | ${u ? u.sessions : "?"} |`,
    );
  }
  return out;
}

function parseArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i += 2) {
    const key = argv[i];
    if (!key?.startsWith("--") || i + 1 >= argv.length) throw new Error(`argument inattendu : ${key}`);
    args[key.slice(2)] = argv[i + 1];
  }
  return args;
}

/** Une lecture facultative : son échec est noté, il n'arrête pas le rapport. */
async function attempt(what, notes, run) {
  try {
    return await run();
  } catch (error) {
    notes.push(`${what} : non lu (${String(error?.message ?? error).slice(0, 160)})`);
    return null;
  }
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  if (!args["bundle-id"]) throw new Error("il manque --bundle-id");
  for (const name of ["ASC_KEY_PATH", "ASC_KEY_ID", "ASC_ISSUER_ID"]) {
    if (!process.env[name]) throw new Error(`il manque la variable ${name}`);
  }
  const api = client({
    keyPem: readFileSync(process.env.ASC_KEY_PATH, "utf8"),
    keyId: process.env.ASC_KEY_ID,
    issuerId: process.env.ASC_ISSUER_ID,
  });
  const bundleId = args["bundle-id"];
  const apps = await api.list(`/v1/apps?filter[bundleId]=${encodeURIComponent(bundleId)}&fields[apps]=bundleId&limit=10`);
  const app = apps.find((a) => a.attributes?.bundleId === bundleId);
  if (!app) throw new Error(`aucune application ${bundleId} sur ce compte`);

  const response = await api.request(
    "GET",
    `/v1/builds?filter[app]=${app.id}&sort=-uploadedDate&limit=8&include=preReleaseVersion,buildBetaDetail&${BUILD_FIELDS}`,
  );
  const rows = rowsFrom(response);
  const notes = [];
  const wanted = (args.expect ? rows.find((r) => r.version === args.expect) : null) ?? rows[0] ?? null;

  const rawGroups =
    (await attempt("groupes de testeurs", notes, () =>
      api.list(`/v1/apps/${app.id}/betaGroups?fields[betaGroups]=isInternalGroup,hasAccessToAllBuilds&limit=50`),
    )) ?? [];
  for (const row of rows) {
    row.usage = await attempt(`usage du build ${row.build}`, notes, async () =>
      usageFrom(await api.request("GET", `/v1/builds/${row.id}/metrics/betaBuildUsages?limit=200`)),
    );
  }

  const groups = [];
  const states = new Map();
  for (const g of rawGroups.slice(0, 10)) {
    // L'état d'invitation d'abord (« a accepté », « a installé ») ; à défaut, le seul compte.
    const testers = await attempt("testeurs d'un groupe", notes, async () => {
      let list;
      try {
        list = await api.list(`/v1/betaGroups/${g.id}/betaTesters?fields[betaTesters]=inviteType,state&limit=200`);
      } catch {
        list = await api.list(`/v1/betaGroups/${g.id}/betaTesters?fields[betaTesters]=inviteType&limit=200`);
      }
      for (const t of list) {
        const state = t.attributes?.state ?? "état non donné";
        states.set(state, (states.get(state) ?? 0) + 1);
      }
      return list.length;
    });
    const hasNewest = wanted
      ? await attempt("builds d'un groupe", notes, async () => {
          const list = await api.list(`/v1/betaGroups/${g.id}/builds?fields[builds]=version&limit=200`);
          return list.some((b) => b.id === wanted.id);
        })
      : null;
    groups.push({
      internal: g.attributes?.isInternalGroup === true,
      allBuilds: g.attributes?.hasAccessToAllBuilds === true,
      testers,
      hasNewest,
    });
  }

  const report = [
    `## Builds de ${bundleId} chez Apple`,
    "",
    ...table(rows),
    "",
    `Groupes de testeurs : ${groups.filter((g) => g.internal).length} interne(s), ${groups.filter((g) => !g.internal).length} externe(s).`,
    `Testeurs par état : ${[...states].map(([k, n]) => `${k} ${n}`).join(", ") || "aucun lu"}.`,
    "",
    ...verdict(rows, groups, args.expect ?? null).map((l) => `- ${l}`),
    ...notes.map((n) => `- (${n})`),
  ].join("\n");
  console.log(report);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${report}\n`);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  main().catch((error) => {
    const message = String(error?.message ?? error);
    console.error(process.env.GITHUB_ACTIONS === "true" ? `::error::${message.split("\n").join("%0A")}` : message);
    process.exit(1);
  });
}
