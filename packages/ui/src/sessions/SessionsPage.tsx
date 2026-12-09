import type { GameId, SessionType } from "@corde/protocol";
import { useEffect, useMemo, useRef, useState } from "react";
import { IconEngineer, IconTrash } from "../dashboard/icons";
import { useT } from "../i18n";
import { fmtBytes, fmtDateTime, fmtDuration, fmtLapTime } from "../lib/format";
import { gameName, gameShort } from "../lib/games";
import { navigate, routeHash } from "../nav/routes";
import {
  deleteSession,
  fetchSessions,
  fetchStorage,
  type SessionRow,
  type StorageStats,
} from "../net/sessions-api";
import { isHub, isHubAdmin } from "../store/hub";
import { useRecording } from "../store/recording";
import {
  clockLabel,
  dayLabel,
  filterSessions,
  gamesOf,
  groupByDay,
  isEmptySession,
  shownSessions,
  tracksOf,
} from "./lib/list";
import { sessionDurationS } from "./lib/stats";
import { RecordingBanner } from "./RecordingBanner";
import {
  errorMessage,
  Notice,
  PageHeader,
  SessionTypeTag,
  sessionTypeKey,
  useAsync,
} from "./shared";

const TYPES: SessionType[] = ["race", "qualify", "practice", "warmup", "test_day"];
const LIST_LIMIT = 500;

function DeleteDialog({
  session,
  onClose,
  onDeleted,
}: {
  session: SessionRow | null;
  onClose: () => void;
  onDeleted: () => void;
}) {
  const { t, lang } = useT();
  const ref = useRef<HTMLDialogElement>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (session && !d.open) {
      setError(null);
      d.showModal();
    } else if (!session && d.open) d.close();
  }, [session]);

  const confirm = async () => {
    if (!session) return;
    setBusy(true);
    try {
      await deleteSession(session.id);
      onDeleted();
      onClose();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };

  const name = session
    ? `${session.track_name} · ${fmtDateTime(session.started_wall_ms, lang)}`
    : "";
  return (
    <dialog className="sheet" ref={ref} onClose={onClose} aria-label={t("sessions.delete.title")}>
      <div className="sheet-head">{t("sessions.delete.title")}</div>
      <div className="sheet-body">
        <p className="dim">{t("sessions.delete.hint", { name })}</p>
        {error && (
          <p className="form-error" role="alert">
            {error.includes("409") ? t("sessions.delete.busy") : error}
          </p>
        )}
      </div>
      <div className="sheet-foot">
        <button type="button" className="btn" onClick={onClose} disabled={busy}>
          {t("common.cancel")}
        </button>
        <button
          type="button"
          className="btn is-danger-solid"
          onClick={() => void confirm()}
          disabled={busy}
        >
          <IconTrash />
          <span>{t("sessions.delete.action")}</span>
        </button>
      </div>
    </dialog>
  );
}

/** Remembered on this device: whether the sessions without a lap are listed. */
const SHOW_EMPTY_KEY = "corde.sessions.showEmpty";

function readShowEmpty(): boolean {
  try {
    return localStorage.getItem(SHOW_EMPTY_KEY) === "1";
  } catch {
    return false;
  }
}

/**
 * « Supprimer les sessions sans tour » : every session in which no lap was completed, removed
 * one after the other once the driver confirms. Nothing is removed without that click.
 */
function SweepDialog({
  victims,
  onClose,
  onDone,
}: {
  victims: SessionRow[] | null;
  onClose: () => void;
  onDone: () => void;
}) {
  const { t } = useT();
  const ref = useRef<HTMLDialogElement>(null);
  const [done, setDone] = useState(0);
  const [failed, setFailed] = useState(0);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (victims && !d.open) {
      setDone(0);
      setFailed(0);
      d.showModal();
    } else if (!victims && d.open) d.close();
  }, [victims]);

  const run = async () => {
    if (!victims) return;
    setBusy(true);
    let bad = 0;
    for (const [i, s] of victims.entries()) {
      try {
        await deleteSession(s.id);
      } catch {
        bad += 1;
        setFailed(bad);
      }
      setDone(i + 1);
    }
    setBusy(false);
    onDone();
    if (bad === 0) onClose();
  };

  const n = victims?.length ?? 0;
  return (
    <dialog
      className="sheet"
      ref={ref}
      onClose={onClose}
      onCancel={(e) => {
        if (busy) e.preventDefault();
      }}
      aria-label={t("sessions.sweep.title")}
    >
      <div className="sheet-head">{t("sessions.sweep.title")}</div>
      <div className="sheet-body">
        <p className="dim">{t("sessions.sweep.hint", { n })}</p>
        {busy && (
          <p className="num" role="status">
            {t("sessions.sweep.progress", { done, n })}
          </p>
        )}
        {!busy && failed > 0 && (
          <p className="form-error" role="alert">
            {t("sessions.sweep.failed", { n: failed })}
          </p>
        )}
      </div>
      <div className="sheet-foot">
        <button type="button" className="btn" onClick={onClose} disabled={busy}>
          {failed > 0 && !busy ? t("common.close") : t("common.cancel")}
        </button>
        {!(failed > 0 && !busy) && (
          <button
            type="button"
            className="btn is-danger-solid"
            onClick={() => void run()}
            disabled={busy || n === 0}
          >
            <IconTrash />
            <span>{t("sessions.sweep.action", { n })}</span>
          </button>
        )}
      </div>
    </dialog>
  );
}

export function SessionsPage() {
  const { t, lang } = useT();
  const revision = useRecording((s) => s.revision);
  const recLaps = useRecording((s) => s.status?.laps ?? -1);
  const recId = useRecording((s) => s.status?.session_id ?? null);
  const [game, setGame] = useState<GameId | "">("");
  const [track, setTrack] = useState("");
  const [type, setType] = useState<SessionType | "">("");
  const [showEmpty, setShowEmpty] = useState(readShowEmpty);
  const [victim, setVictim] = useState<SessionRow | null>(null);
  const [sweep, setSweep] = useState<SessionRow[] | null>(null);

  const sessions = useAsync(
    (signal) => fetchSessions({ limit: LIST_LIMIT }, signal),
    [revision, recLaps],
  );
  const storage = useAsync<StorageStats>((signal) => fetchStorage(signal), [revision, recLaps]);

  const all = sessions.data ?? [];
  const empty = useMemo(() => all.filter((s) => isEmptySession(s, recId)), [all, recId]);
  const shown = useMemo(() => shownSessions(all, showEmpty, recId), [all, showEmpty, recId]);
  const games = useMemo(() => gamesOf(shown), [shown]);
  // One game only: nothing to tell apart, no column and no choice for it.
  const severalGames = useMemo(() => new Set(all.map((s) => s.game)).size > 1, [all]);
  // A choice that no longer exists (its last session deleted, the empty ones hidden) is dropped.
  const gameOn = game && games.some((g) => g.game === game) ? game : "";
  const inGame = useMemo(
    () => filterSessions(shown, { game: gameOn, track: "", type: "", showEmpty }),
    [shown, gameOn, showEmpty],
  );
  const tracks = useMemo(() => tracksOf(inGame), [inGame]);
  const trackOn = tracks.includes(track) ? track : "";
  const rows = useMemo(
    () => filterSessions(inGame, { game: "", track: trackOn, type, showEmpty }),
    [inGame, trackOn, type, showEmpty],
  );
  const groups = useMemo(() => groupByDay(rows), [rows]);

  const toggleEmpty = (on: boolean) => {
    setShowEmpty(on);
    try {
      localStorage.setItem(SHOW_EMPTY_KEY, on ? "1" : "0");
    } catch {
      // private window: the choice lasts as long as the page
    }
  };

  const trackOf = (id: string) => all.find((s) => s.id === id)?.track_name;
  const trackName = (s: SessionRow) => s.track_name.trim() || t("sessions.unknownTrack");
  const mayDelete = !isHub() || isHubAdmin();
  const columns = severalGames ? 9 : 8;

  const list = (() => {
    if (sessions.error && all.length === 0) {
      return (
        <Notice
          kind="error"
          title={t("common.serverError", { msg: sessions.error })}
          action={
            <button type="button" className="btn" onClick={sessions.reload}>
              {t("common.retry")}
            </button>
          }
        />
      );
    }
    if (sessions.loading && all.length === 0) {
      return <Notice kind="loading">{t("common.loading")}</Notice>;
    }
    if (all.length === 0) {
      return (
        <Notice kind="empty" title={t("sessions.empty.title")}>
          {t("sessions.empty.hint")}
        </Notice>
      );
    }
    if (rows.length === 0) {
      return (
        <Notice kind="empty">
          {shown.length === 0
            ? t("sessions.onlyEmpty", { n: empty.length })
            : t("sessions.emptyFiltered")}
        </Notice>
      );
    }
    return (
      <div className="tbl-wrap">
        <table className="tbl sessions-tbl">
          <thead>
            <tr>
              <th>{t("sessions.col.time")}</th>
              {severalGames && <th>{t("sessions.col.game")}</th>}
              <th>{t("sessions.col.track")}</th>
              <th>{t("sessions.col.type")}</th>
              <th>{t("sessions.col.car")}</th>
              <th className="is-num">{t("sessions.col.laps")}</th>
              <th className="is-num">{t("sessions.col.best")}</th>
              <th className="is-num">{t("sessions.col.duration")}</th>
              <th aria-label={t("common.delete")} />
            </tr>
          </thead>
          {groups.map((g) => (
            <tbody key={g.day}>
              <tr className="sessions-day">
                <th colSpan={columns} scope="rowgroup">
                  <span className="sessions-day-name">{dayLabel(g.day, lang)}</span>
                  <span className="sessions-day-sum dim">
                    {g.rows.length === 1
                      ? t("sessions.countOne")
                      : t("sessions.count", { n: g.rows.length })}
                    {" · "}
                    {g.laps === 1
                      ? t("sessions.day.lapsOne")
                      : t("sessions.day.laps", { n: g.laps })}
                  </span>
                </th>
              </tr>
              {g.rows.map((s) => {
                const live = s.id === recId && s.ended_wall_ms === null;
                const href = routeHash({ page: "session", id: s.id });
                return (
                  <tr
                    key={s.id}
                    className={`is-link${live ? " is-live" : ""}${s.lap_count === 0 && !live ? " is-muted" : ""}`}
                    onClick={(e) => {
                      if ((e.target as HTMLElement).closest("button, a")) return;
                      navigate({ page: "session", id: s.id });
                    }}
                  >
                    <td className="num c-time">
                      <a
                        href={href}
                        className="cell-link"
                        title={fmtDateTime(s.started_wall_ms, lang)}
                      >
                        {clockLabel(s.started_wall_ms, lang)}
                      </a>
                      {live && <span className="livetag">{t("sessions.inProgress")}</span>}
                    </td>
                    {severalGames && (
                      <td className="c-game">
                        <span className={`gametag is-${s.game}`} title={gameName(s.game)}>
                          {gameShort(s.game) || "?"}
                        </span>
                      </td>
                    )}
                    <td className={`is-strong c-track${s.track_name.trim() ? "" : " is-unknown"}`}>
                      {trackName(s)}
                    </td>
                    <td className="c-type">
                      <SessionTypeTag type={s.session_type} />
                    </td>
                    <td className="c-car">
                      <span className="is-strong">{s.vehicle_model || s.vehicle_name || "—"}</span>
                      {s.class_name && <span className="dim"> · {s.class_name}</span>}
                    </td>
                    <td className="num is-num c-laps" data-label={t("sessions.col.laps")}>
                      {s.lap_count}
                    </td>
                    <td className="num is-num is-best c-best" data-label={t("sessions.col.best")}>
                      {fmtLapTime(s.best_lap_s)}
                    </td>
                    <td className="num is-num dim c-dur" data-label={t("sessions.col.duration")}>
                      {fmtDuration(sessionDurationS(s.started_wall_ms, s.ended_wall_ms) || null)}
                    </td>
                    <td className="is-actions c-act">
                      <a
                        className="btn is-icon is-engineer"
                        href={routeHash({ page: "engineer", id: s.id })}
                        aria-label={t("eng.open")}
                        title={t("eng.openHint")}
                      >
                        <IconEngineer />
                      </a>
                      {mayDelete && (
                        <button
                          type="button"
                          className="btn is-icon is-danger"
                          aria-label={t("common.delete")}
                          title={live ? t("sessions.delete.busy") : t("common.delete")}
                          disabled={live}
                          onClick={() => setVictim(s)}
                        >
                          <IconTrash />
                        </button>
                      )}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          ))}
        </table>
      </div>
    );
  })();

  const hidden = showEmpty ? 0 : empty.length;
  return (
    <div className="sessions-page">
      {!isHub() && <RecordingBanner trackOf={trackOf} />}
      <PageHeader
        title={t("sessions.title")}
        subtitle={
          all.length > 0 ? (
            <>
              {shown.length === 1
                ? t("sessions.countOne")
                : t("sessions.count", { n: shown.length })}
              {hidden > 0 && ` · ${t("sessions.hiddenEmpty", { n: hidden })}`}
            </>
          ) : undefined
        }
        actions={
          all.length > 0 && (
            <div className="filters">
              <label className="filter">
                <span className="dim">{t("sessions.filter.track")}</span>
                <select
                  className="select"
                  value={trackOn}
                  onChange={(e) => setTrack(e.target.value)}
                >
                  <option value="">{t("sessions.filter.allTracks")}</option>
                  {tracks
                    .filter((name) => name !== "")
                    .map((name) => (
                      <option key={name} value={name}>
                        {name}
                      </option>
                    ))}
                </select>
              </label>
              <label className="filter">
                <span className="dim">{t("sessions.filter.type")}</span>
                <select
                  className="select"
                  value={type}
                  onChange={(e) => setType(e.target.value as SessionType | "")}
                >
                  <option value="">{t("sessions.filter.allTypes")}</option>
                  {TYPES.map((ty) => (
                    <option key={ty} value={ty}>
                      {t(sessionTypeKey(ty))}
                    </option>
                  ))}
                </select>
              </label>
            </div>
          )
        }
      />
      {all.length > 0 && (severalGames || empty.length > 0) && (
        <div className="sessions-bar">
          {severalGames && (
            <div className="seg sessions-games">
              <button
                type="button"
                className={`seg-btn${gameOn === "" ? " is-on" : ""}`}
                aria-pressed={gameOn === ""}
                onClick={() => setGame("")}
              >
                {t("sessions.filter.allGames")}{" "}
                <span className="seg-count num">{shown.length}</span>
              </button>
              {games.map((g) => (
                <button
                  key={g.game}
                  type="button"
                  className={`seg-btn${gameOn === g.game ? " is-on" : ""}`}
                  aria-pressed={gameOn === g.game}
                  title={gameName(g.game)}
                  onClick={() => setGame(g.game)}
                >
                  {gameShort(g.game) || g.game} <span className="seg-count num">{g.count}</span>
                </button>
              ))}
            </div>
          )}
          {empty.length > 0 && (
            <label className="switch sessions-empty-switch">
              <input
                type="checkbox"
                checked={showEmpty}
                onChange={(e) => toggleEmpty(e.target.checked)}
              />
              <span>{t("sessions.showEmpty", { n: empty.length })}</span>
            </label>
          )}
        </div>
      )}
      {list}
      <footer className="page-foot dim">
        {storage.data ? (
          <>
            <span>{t("sessions.storage")}</span>
            <span className="num">
              {t("sessions.storageDetail", {
                sessions: storage.data.sessions,
                files: storage.data.files,
                size: fmtBytes(storage.data.total_bytes, lang),
              })}
            </span>
            <span className="faint page-foot-path">{storage.data.path}</span>
          </>
        ) : storage.error ? (
          <span>{t("common.serverError", { msg: storage.error })}</span>
        ) : null}
        {mayDelete && empty.length > 0 && (
          <button type="button" className="link sessions-sweep" onClick={() => setSweep(empty)}>
            {t("sessions.sweep.open", { n: empty.length })}
          </button>
        )}
      </footer>
      <DeleteDialog
        session={victim}
        onClose={() => setVictim(null)}
        onDeleted={() => {
          sessions.reload();
          storage.reload();
        }}
      />
      <SweepDialog
        victims={sweep}
        onClose={() => setSweep(null)}
        onDone={() => {
          sessions.reload();
          storage.reload();
        }}
      />
    </div>
  );
}
