/** A command line program that is on this PC: whether it can be used, and how much of its plan is used up. */
import { Badge, Button, Hint, Logo, Meters, Problem, Progress, Tile, type StateTone } from "@noah/ui";
import { LogIn, Settings2 } from "@noah/ui/signs";
import { api, type Cli } from "../api";
import type { Language, T } from "../i18n";
import { accountName, cliState, planName, resetText, windowText } from "./model";

const TONES: Record<ReturnType<typeof cliState>, StateTone> = { looking: "plain", missing: "plain", present: "plain", signedOut: "warn", full: "danger", ready: "good" };

export function StateBadge({ cli, t }: { cli: Cli; t: T }) {
  const state = cliState(cli, true);
  return <Badge dot tone={TONES[state]}>{t(`cli.${state}`)}</Badge>;
}

/** How much of each limit is used up, for meters. */
export function limits(cli: Cli, language: Language, t: T) {
  return (cli.usage?.limits ?? []).map((limit) => ({
    name: windowText(limit, t),
    percent: limit.usedPercent,
    note: limit.resetsAt === null ? undefined : t("usage.resets", { time: resetText(limit.resetsAt, Date.now(), language) }),
  }));
}

export function CliCard({ cli, problem, language, t, run, onManage }: {
  cli: Cli; problem: string | null; language: Language; t: T; run: (work: Promise<void>) => void; onManage: () => void;
}) {
  const state = cliState(cli, true);
  const at = cli.accounts.findIndex(({ active }) => active);
  const account = cli.accounts[at];
  const meters = limits(cli, language, t);
  return (
    <li className="ai">
      <Tile><Logo of={cli.id} name={cli.name} size={28} /></Tile>
      <div className="ai-name">
        <h3>{cli.name}</h3>
        <p>{[cli.maker, planName(cli.usage?.plan ?? cli.plan)].filter(Boolean).join(", ")}</p>
        {account && (cli.accounts.length > 1 || account.name) && <p>{accountName(account, at, t)}</p>}
        {!cli.work && !cli.waiting && <StateBadge cli={cli} t={t} />}
      </div>
      <div className="ai-use">
        {(cli.work || cli.waiting) && <Progress text={t(cli.work ? `cli.${cli.work}` : "cli.waiting")} />}
        {meters.length > 0 && <Meters items={meters} />}
        {problem ? <Problem>{problem}</Problem> : !cli.work && !cli.waiting && (state === "signedOut" || state === "present") && <Hint>{t(`cli.${state}Hint`, { name: cli.name })}</Hint>}
      </div>
      {!cli.work && (
        <div className="ai-do">
          {(state === "signedOut" || state === "present") && !cli.waiting && <Button small kind={state === "signedOut" ? "primary" : "plain"} icon={LogIn} aria-label={`${t("cli.signIn")} ${cli.name}`} onClick={() => run(api.signInCli(cli.id))}>{t("cli.signIn")}</Button>}
          <Button small icon={Settings2} aria-label={`${t("cli.manage")} ${cli.name}`} onClick={onManage}>{t("cli.manage")}</Button>
        </div>
      )}
    </li>
  );
}
